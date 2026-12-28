//! A person's page's listing (§2.3, "A person's page"): each section's items,
//! the ones the library holds first, in the page's order of them, then what the
//! catalogs list beyond those, with how many of each, and whether each list is
//! saved whole.
//!
//! A section's list is two parts read on one snapshot: its *held* part, the
//! albums of an album section or the rows of the *Works* list
//! ([`person_albums`](super::person_albums),
//! [`composer_page`](super::composer_page)), then its *catalog* part
//! ([`catalog`]), which begins with the albums and works a catalog lists that
//! the library holds and no credit lists on the person's page. A row's key is
//! its part's number with the key it has in the part.

mod catalog;
mod key_reads;
mod sections;
pub(crate) use key_reads::person_listing_key_at;
pub(crate) use sections::subscribe_person_listing;
use sections::LackedDiscogsPlace;

use crate::reads::composer_page::{ComposerWorkEntry, PageParts};
use crate::reads::person_albums::{role_parameters, selected_role};
use crate::types::{BridgeLackedItem, BridgeListedAlbum, BridgeListedWork};
use bae_bridge_shared::reads::album_card::AlbumGridCard;
use bae_bridge_shared::reads::work_rows::ListedWork;
use bae_store::list_windows::{sql_bound, OrderKey, RowsBefore, SortValue, WindowRead};
use bae_store::query::to_u64;
use bae_store::{exactly_one, DbError, ListWindow, Store};
use bae_views::person_page::PersonSectionKind;
use catalog::{CatalogPartBeforeParams, CatalogPartTopParams, CatalogPartWindowParams};

/// The part of a section's list the library holds, as the keys of its rows
/// number it.
const HELD: i64 = 0;
/// The part of a section's list that the catalogs list beyond the library's.
const CATALOG: i64 = 1;

/// The catalog items `section` lists: their kind, role and role words.
fn catalog_columns(section: &PersonSectionKind) -> (String, Option<String>, Option<String>) {
    let kind = match section {
        PersonSectionKind::Albums => "albums",
        PersonSectionKind::Works => "works",
        PersonSectionKind::Members => "members",
        PersonSectionKind::MemberOf => "member_of",
        PersonSectionKind::Role(_) => "role",
    };
    let (role, role_words) = role_parameters(selected_role(section).as_ref());
    (kind.to_string(), role, role_words)
}

/// A row of a section's list as its part's read gives it.
enum ListingEntry {
    Album(AlbumGridCard),
    Work(ComposerWorkEntry),
    CataloguedWork(ListedWork),
    Lacked(BridgeLackedItem),
    /// A row of an item the library holds, whose album or work was not read.
    Missing(String),
}

impl ListingEntry {
    /// The row of a section of albums. The tiles of the *Albums* section
    /// (`own`) show a year alone, so its albums name no artist.
    fn album(self, own: bool) -> Result<BridgeListedAlbum, DbError> {
        Ok(match self {
            Self::Album(card) => {
                let mut album = card.record()?;
                if own {
                    album.display_artist_line = None;
                }
                BridgeListedAlbum::Held { album }
            }
            Self::Lacked(mut item) => {
                if own {
                    item.credit = None;
                }
                BridgeListedAlbum::Lacked { item }
            }
            Self::Work(_) | Self::CataloguedWork(_) => {
                return Err(DbError::unreadable("an album section's row", "a work"))
            }
            Self::Missing(id) => return Err(DbError::unreadable("a listed item's album", id)),
        })
    }

    /// The row of the *Works* section.
    fn work(self) -> Result<BridgeListedWork, DbError> {
        Ok(match self {
            Self::Work(work) => BridgeListedWork::Credited { work: work.row()? },
            Self::CataloguedWork(work) => BridgeListedWork::Catalogued { work: work.record()? },
            Self::Lacked(item) => BridgeListedWork::Lacked { item },
            Self::Album(_) => {
                return Err(DbError::unreadable("the Works section's row", "an album"))
            }
            Self::Missing(id) => return Err(DbError::unreadable("a listed item's work", id)),
        })
    }
}

/// The four values of a catalog part's order `key` holds.
fn catalog_key_values(key: &OrderKey) -> Result<[SortValue; 4], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a listing's catalog key", key.values().len()))
}

/// The read of the rows of the catalog part of `section` from `from`, at most
/// `limit`, each with its key in the part.
fn catalog_rows_read(
    artist: &str,
    section: &PersonSectionKind,
    from: Option<&OrderKey>,
    limit: u64,
) -> Result<coven::ReadAs<(ListingEntry, OrderKey)>, DbError> {
    let artist = artist.to_string();
    let (kind, role, role_words) = catalog_columns(section);
    let limit = sql_bound(limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = OrderKey::new(vec![
                    row.order_key_0,
                    row.order_key_1,
                    row.order_key_2,
                    row.order_key_3,
                ]);
                let entry = match (row.catalog_album, row.card, row.catalog_work, row.work) {
                    (Some(_), Some(card), _, _) => ListingEntry::Album(card),
                    (_, _, Some(_), Some(work)) => ListingEntry::CataloguedWork(work),
                    (None, _, None, _) => ListingEntry::Lacked(BridgeLackedItem {
                        id: row.catalog_id,
                        title: row.catalog_title,
                        year: row.catalog_year,
                        credit: row.catalog_credit,
                        cover_url: row.catalog_cover,
                    }),
                    _ => ListingEntry::Missing(row.catalog_id),
                };
                (entry, key)
            })
        };
    }
    Ok(match from {
        None => rows!(CatalogPartTopParams { artist, kind, role, role_words, limit }),
        Some(from) => {
            let [order_key_0, order_key_1, order_key_2, order_key_3] = catalog_key_values(from)?;
            rows!(CatalogPartWindowParams {
                artist,
                kind,
                role,
                role_words,
                order_key_0,
                order_key_1,
                order_key_2,
                order_key_3,
                limit,
            })
        }
    })
}

/// The read of the rows of the held part of `section` in `window`, each with
/// its key in the part.
fn held_rows_read(
    artist: &str,
    section: &PersonSectionKind,
    window: &ListWindow,
) -> Result<coven::ReadAs<(ListingEntry, OrderKey)>, DbError> {
    if *section == PersonSectionKind::Works {
        crate::reads::composer_page::window_rows_read(
            artist,
            PageParts::WorksOnly,
            window,
            |entry| ListingEntry::Work(ComposerWorkEntry::from_page(entry)),
        )
    } else {
        crate::reads::person_albums::person_album_entries_read(
            artist,
            section,
            window,
            ListingEntry::Album,
        )
    }
}

/// The read of how many rows the held part of `section` has and how many
/// items they show.
fn held_total_read(artist: &str, section: &PersonSectionKind) -> coven::ReadAs<(i64, i64)> {
    if *section == PersonSectionKind::Works {
        crate::reads::composer_page::works_total_read(artist)
    } else {
        crate::reads::person_albums::person_album_total_read(artist, section)
    }
}

/// The read of how many rows of the held part of `section` come before the
/// row at `key` of it.
fn held_before_read(
    artist: &str,
    section: &PersonSectionKind,
    key: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    if *section == PersonSectionKind::Works {
        crate::reads::composer_page::rows_before_read(artist, PageParts::WorksOnly, key)
    } else {
        crate::reads::person_albums::person_album_before_read(artist, section, key)
    }
}

/// The read of how many rows of the catalog part of `section` come before the
/// row at `key` of it.
fn catalog_before_read(
    artist: &str,
    section: &PersonSectionKind,
    key: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    let [order_key_0, order_key_1, order_key_2, order_key_3] = catalog_key_values(key)?;
    let (kind, role, role_words) = catalog_columns(section);
    let statement = CatalogPartBeforeParams {
        artist: artist.to_string(),
        kind,
        role,
        role_words,
        order_key_0,
        order_key_1,
        order_key_2,
        order_key_3,
    };
    Ok(coven::ReadAs::new(statement, |row| row.entries))
}

/// The part of a list the window starts in, and the key it starts at in that
/// part; none from the list's top.
fn window_start(window: &ListWindow) -> Result<(i64, Option<OrderKey>), DbError> {
    let Some(from) = &window.from else { return Ok((HELD, None)) };
    let unreadable = || DbError::unreadable("a listing's key", from.values().len());
    let (part, key) = from.values().split_first().ok_or_else(unreadable)?;
    match part {
        SortValue::Integer(part @ (HELD | CATALOG)) => {
            Ok((*part, Some(OrderKey::new(key.to_vec()))))
        }
        _ => Err(unreadable()),
    }
}

/// The key that the row at `key` of the part `part` has in the whole list.
fn list_key(part: i64, key: OrderKey) -> OrderKey {
    let mut values = vec![SortValue::Integer(part)];
    values.extend_from_slice(key.values());
    OrderKey::new(values)
}

/// What a window of a section's list reads on one snapshot: the held part's
/// rows, unless the window starts in the catalog part, the catalog part's
/// rows, how many rows the held part has, for a window from a key, how many
/// rows of the part it starts in come before the key, and what says where the
/// person's page ends the section.
type WindowReads = coven::Both<
    coven::Maybe<(), coven::ReadAs<(ListingEntry, OrderKey)>>,
    coven::Both<
        coven::ReadAs<(ListingEntry, OrderKey)>,
        coven::Both<
            coven::Both<coven::ReadAs<(i64, i64)>, coven::Maybe<OrderKey, coven::ReadAs<u64>>>,
            EndReads,
        >,
    >,
>;

/// How many rows the whole list has and how many items they show; for the
/// *Works* section, how many rows cover the library's first works; and for a
/// section of albums, what says where the Discogs data notice under the whole
/// list opens.
type EndReads = coven::Both<
    coven::ReadAs<(i64, i64)>,
    coven::Both<
        coven::Maybe<(), coven::ReadAs<i64>>,
        coven::Maybe<(), coven::ReadAs<LackedDiscogsPlace>>,
    >,
>;

/// One window of a section's list, with where the person's page ends the
/// section.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ListingWindow {
    /// An album or role section's ([`BridgeListedRows::Albums`](crate::types::BridgeListedRows::Albums)).
    Albums { read: WindowRead<BridgeListedAlbum>, count: u64, discogs_page: Option<url::Url> },
    /// The *Works* section's ([`BridgeListedRows::Works`](crate::types::BridgeListedRows::Works)).
    Works { read: WindowRead<BridgeListedWork>, shown: u64 },
}

fn window_read(
    artist: &str,
    section: &PersonSectionKind,
    window: &ListWindow,
) -> Result<WindowReads, DbError> {
    let (part, key) = window_start(window)?;
    let held = coven::Maybe::try_new((part == HELD).then_some(()), |_| {
        let held = ListWindow { from: key.clone(), limit: window.limit };
        held_rows_read(artist, section, &held)
    })?;
    let catalog_from = if part == CATALOG { key.as_ref() } else { None };
    let catalog = catalog_rows_read(artist, section, catalog_from, window.limit)?;
    let before = coven::Maybe::try_new(key, |key| {
        if part == CATALOG {
            catalog_before_read(artist, section, key)
        } else {
            held_before_read(artist, section, key)
        }
    })?;
    let total = held_total_read(artist, section);
    let is_works = *section == PersonSectionKind::Works;
    let works_rows = coven::Maybe::try_new(is_works.then_some(()), |()| {
        let rows =
            coven::ReadAs::new(crate::reads::person_page::shown_works_rows_read(artist), |row| {
                row.entries
            });
        Ok::<_, DbError>(rows)
    })?;
    let discogs = coven::Maybe::try_new((!is_works).then_some(()), |()| {
        Ok::<_, DbError>(sections::lacked_discogs_read(artist))
    })?;
    let end = coven::Both(length_read(artist, section), coven::Both(works_rows, discogs));
    Ok(coven::Both(held, coven::Both(catalog, coven::Both(coven::Both(total, before), end))))
}

/// Follow one window of the list of `section` of the page of `artist`.
pub(crate) fn subscribe_person_listing_window(
    store: &Store,
    artist: &str,
    section: PersonSectionKind,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, ListingWindow, DbError> {
    let artist = artist.to_string();
    let own = section == PersonSectionKind::Albums;
    let (_, role, role_words) = catalog_columns(&section);
    store
        .subscribe_reconfigurable(initial, move |window| window_read(&artist, &section, window))
        .process(move |window, (held, (catalog, ((total, before), (length, ends))))| {
            let (works_rows, discogs) = ends;
            let (part, _) = window_start(window)?;
            let (held_rows, held_items) = exactly_one::<coven::ReadAs<(i64, i64)>, _>(total)?;
            let (length, _) = exactly_one::<coven::ReadAs<(i64, i64)>, _>(length)?;
            let mut before = match before {
                Some((_, counted)) => exactly_one::<coven::ReadAs<u64>, _>(counted)?,
                None => 0,
            };
            if part == CATALOG {
                before += to_u64(held_rows, "a count")?;
            }
            let held = held.map(|(_, rows)| rows).unwrap_or_default();
            let limit = usize::try_from(window.limit).unwrap_or(usize::MAX);
            let rows = held
                .into_iter()
                .map(|(entry, key)| (entry, list_key(HELD, key)))
                .chain(catalog.into_iter().map(|(entry, key)| (entry, list_key(CATALOG, key))))
                .take(limit)
                .collect();
            let read =
                WindowRead { window: window.clone(), before: RowsBefore::from(before), rows };
            Ok(match works_rows {
                Some((_, works_rows)) => {
                    let works_rows = exactly_one::<coven::ReadAs<i64>, _>(works_rows)?;
                    ListingWindow::Works {
                        read: read.try_map_rows(ListingEntry::work)?,
                        shown: sections::works_rows_shown(
                            to_u64(works_rows, "a count")?,
                            to_u64(held_items, "a count")?,
                            to_u64(length - held_rows, "a count")?,
                        )?,
                    }
                }
                None => {
                    let places = discogs.map(|(_, places)| places).unwrap_or_default();
                    ListingWindow::Albums {
                        read: read.try_map_rows(|entry| entry.album(own))?,
                        count: to_u64(length, "a count")?,
                        discogs_page: sections::whole_list_discogs_page(
                            places,
                            &role,
                            &role_words,
                        )?,
                    }
                }
            })
        })
}

// How many rows the list of a section of albums of the artist `artist` has, and
// how many albums they show: the library's, then the catalogs'.
coven::read!(
    ListedAlbumsLength(
        artist: String,
        kind: String,
        role: Option<String>,
        role_words: Option<String>
    ) { rows: i64, items: i64 },
    r#"
    SELECT held.entries + listed.entries AS rows, held.entries + listed.entries AS items
    FROM @crate::reads::person_albums::SectionAlbumCount(
             artist: :artist, role: :role, role_words: :role_words) AS held
    JOIN (SELECT COUNT(*) AS entries
          FROM @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words)
          AS part) AS listed ON 1
"#
);

// [`ListedAlbumsLength`] for the *Works* section, whose library rows count the
// parts beneath its works.
coven::read!(
    ListedWorksLength(
        artist: String,
        max_section: i64,
        kind: String,
        role: Option<String>,
        role_words: Option<String>
    ) {
        rows: i64,
        items: i64,
    },
    r#"
    SELECT held.entries + listed.entries AS rows, held.works + listed.entries AS items
    FROM @crate::reads::composer_page::ComposerListingLength(
             artist: :artist, max_section: :max_section) AS held
    JOIN (SELECT COUNT(*) AS entries
          FROM @crate::reads::person_listing::catalog::CatalogPart(
                   artist: :artist, kind: :kind, role: :role, role_words: :role_words)
          AS part) AS listed ON 1
"#
);

/// Follow how many rows the list of `section` of the page of `artist` has, and
/// how many items they show.
pub fn subscribe_person_listing_count(
    store: &Store,
    artist: &str,
    section: &PersonSectionKind,
) -> coven::LiveQuery<(u64, u64), DbError> {
    let lengths =
        |(rows, items): (i64, i64)| Ok((to_u64(rows, "a count")?, to_u64(items, "a count")?));
    store
        .subscribe(length_read(artist, section))
        .process(move |rows| lengths(exactly_one::<coven::ReadAs<(i64, i64)>, _>(rows)?))
}

/// The read of how many rows the list of `section` of the page of `artist` has
/// and how many items they show.
fn length_read(artist: &str, section: &PersonSectionKind) -> coven::ReadAs<(i64, i64)> {
    let artist = artist.to_string();
    let (kind, role, role_words) = catalog_columns(section);
    if *section == PersonSectionKind::Works {
        let max_section = PageParts::WorksOnly.max_section();
        coven::ReadAs::new(
            ListedWorksLengthParams { artist, max_section, kind, role, role_words },
            |row| (row.rows, row.items),
        )
    } else {
        coven::ReadAs::new(ListedAlbumsLengthParams { artist, kind, role, role_words }, |row| {
            (row.rows, row.items)
        })
    }
}

#[cfg(test)]
mod held_tests;
#[cfg(test)]
mod share_tests;
#[cfg(test)]
#[path = "person_listing_tests.rs"]
mod tests;
