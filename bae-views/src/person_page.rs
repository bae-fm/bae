//! A person's page's sections (§2.3): what each section lists, whatever the
//! person did: an artist or composer, or anyone credited on a role. The works
//! come from a composer page's rows (`composer_detail.sql`), the albums from
//! the albums an artist's credits list (`album_person_link`) and the role
//! sections from the credits of releases and tracks.

use super::*;
use crate::album::{
    appearance_of, AlbumCardRow, PersonAlbumCountParams, PersonAlbumKeyAtParams,
    PersonAlbumTopParams, PersonAlbumWindowParams, PersonAlbumsBeforeParams,
};
use bae_store::list_windows::SortValue;
use bae_store::statement_optional;
use bae_types::credit_role::{CreditRole, CreditedAs};

/// One row of a person's *Works* section: a work, or a part listed beneath
/// the work it is part of.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonWork {
    /// What a screen tells the row apart by: a work shows once for each work
    /// it is part of.
    pub id: i64,
    pub work: DbWorkSummary,
    /// Whether the row is a part, which the section draws beneath its work.
    pub part: bool,
    /// The work whose page the row opens: the work itself, and for a part the
    /// work it is listed beneath.
    pub page_work_id: String,
}

/// The row of the *Works* section that a composer page row is. A row of the
/// section's reads is always a work, since they list the page's works part
/// alone.
fn person_work_of(row: DbComposerDetailRow) -> Result<PersonWork, DbError> {
    match row.item {
        DbComposerDetailItem::Work { work, part } => {
            let page_work_id = if part { row.group } else { work.work.id.clone() };
            Ok(PersonWork { id: row.entry, work, part, page_work_id })
        }
        DbComposerDetailItem::ReleaseCredit(_) | DbComposerDetailItem::TrackCredit(_) => {
            Err(DbError::unreadable("a person page's works row", row.entry))
        }
    }
}

/// How long the Works list of a person's page is: its rows, which include the
/// parts beneath each work, and how many of them are works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorksCount {
    pub rows: u64,
    pub works: u64,
}

/// One section of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonSectionKind {
    Albums,
    Works,
    /// The members of the band.
    Members,
    /// The bands the person is a member of.
    MemberOf,
    /// The albums the person holds this role on.
    Role(CreditRole),
}

impl PersonSectionKind {
    /// The columns a role section's credits hold its role in, `None` for the
    /// sections that are no role.
    fn role_columns(&self) -> (Option<String>, Option<String>) {
        match self {
            Self::Role(role) => {
                let columns = CreditedAs { role: role.clone(), qualifiers: Vec::new() }.columns();
                (Some(columns.role.to_string()), columns.role_words)
            }
            Self::Albums | Self::Works | Self::Members | Self::MemberOf => (None, None),
        }
    }
}

// How many rows of the Works list of the artist `artist` shows as cover its
// first `works` works with the parts beneath them, in the list's order.
coven::fragment!(
    PersonWorksRows complete(artist: String, works: i64) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM composer_detail_row AS listing
    WHERE listing.person_id = (SELECT asked.shown_person_id
              FROM @bae_records::records::browse_fragments::ShownPerson AS asked
              WHERE asked.person_id = :artist)
      AND listing.section = 0
      AND listing.group_id IN (
          SELECT first.group_id
          FROM composer_detail_row AS first
          WHERE first.person_id = listing.person_id AND first.section = 0 AND first.place = 0
          ORDER BY first.group_title_sort_key, first.group_id
          LIMIT :works)
"#
);

// Each album or work that a section of a person's page lists, one row for
// each: its holder, the section's kind ('albums', 'works', 'members', 'member_of' or 'role'), the
// role of a role section, where the section comes in the page's order
// (albums, works, members, member of, then each role, musicians before
// production before the rest) and the item. An album a person holds a role on through several
// credits is one item.
coven::fragment!(
    PersonSectionItem {
        item_holder: sql,
        item_kind: sql,
        item_role: sql,
        item_role_words: sql,
        item_rank: sql,
        item_id: sql
    },
    r#"
    SELECT link.person_id AS item_holder, 'albums' AS item_kind, NULL AS item_role,
           NULL AS item_role_words, 0 AS item_rank, link.album_id AS item_id
    FROM album_person_link AS link
    UNION ALL
    SELECT listing.person_id, 'works', NULL, NULL, 1, listing.item_id
    FROM composer_detail_row AS listing
    WHERE listing.section = 0 AND listing.place = 0
    UNION ALL
    SELECT edge.shown_band, 'members', NULL, NULL, 2, edge.shown_member
    FROM @bae_records::records::person_members::ShownMembership AS edge
    UNION ALL
    SELECT edge.shown_member, 'member_of', NULL, NULL, 3, edge.shown_band
    FROM @bae_records::records::person_members::ShownMembership AS edge
    UNION ALL
    SELECT held.holder_id, 'role', held.held_role, held.held_role_words, 4 + held.held_rank,
           held.held_album
    FROM @bae_records::records::person_role_fragments::PersonRoleCredit AS held
    JOIN album_listing AS listing ON listing.album_id = held.held_album
"#
);

// Each section of each person's page, one row for each: its holder, its kind
// ('albums', 'works', 'members', 'member_of' or 'role'), the role of a role
// section, how many albums, rows or people it lists and where it comes in the
// page's order (albums, works, members, member of, then each role, musicians
// before production before the rest). A section with nothing is no row.
coven::fragment!(
    PersonSectionRow complete {
        section_holder: sql,
        section_kind: String,
        section_role: Option<String>,
        section_role_words: Option<String>,
        section_entries: i64,
        section_rank: i64
    },
    r#"
    SELECT item.item_holder AS section_holder, item.item_kind AS section_kind,
           item.item_role AS section_role, item.item_role_words AS section_role_words,
           COUNT(DISTINCT item.item_id) AS section_entries, MIN(item.item_rank) AS section_rank
    FROM @crate::person_page::PersonSectionItem AS item
    GROUP BY item.item_holder, item.item_kind, item.item_role, item.item_role_words
"#
);

/// One section of a person's page as a row's JSON lists it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SectionEntry {
    pub kind: String,
    pub role: Option<String>,
    pub role_words: Option<String>,
    pub entries: i64,
}

impl LibraryViews {
    /// Follow one window of the *Works* section of `artist`'s page: the rows
    /// at or after a key of its order, each a work or a part listed beneath
    /// one.
    pub fn subscribe_person_works_window(
        &self,
        artist: &str,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<PersonWork>, bae_store::DbError>
    {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                crate::composer_detail::composer_page_window_read(
                    &artist,
                    crate::composer_detail::PageParts::WorksOnly,
                    window,
                )
            })
            .process(|window, rows| {
                let read = crate::composer_detail::composer_page_window_of(window, rows)?;
                let rows = read
                    .rows
                    .into_iter()
                    .map(|(row, key)| Ok((person_work_of(row)?, key)))
                    .collect::<Result<_, DbError>>()?;
                Ok(WindowRead { window: read.window, rows })
            })
    }

    /// Follow how long the Works list of `artist`'s page is: its rows, which
    /// include the parts beneath each work, and how many of them are works.
    pub fn subscribe_person_works_count(
        &self,
        artist: &str,
    ) -> coven::LiveQuery<WorksCount, bae_store::DbError> {
        self.store
            .subscribe_row(crate::composer_detail::ComposerPageLengthParams {
                artist: artist.to_string(),
                max_section: crate::composer_detail::PageParts::WorksOnly.max_section(),
            })
            .process(|row| {
                Ok(WorksCount { rows: list_count(row.entries)?, works: list_count(row.works)? })
            })
    }

    /// Follow one window of the albums of the section of `artist`'s page that
    /// `kind` names, an *Albums* or a role section: the rows from a key of its
    /// order on.
    pub fn subscribe_person_album_window(
        &self,
        artist: &str,
        kind: &PersonSectionKind,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<DbAlbumAppearance>, bae_store::DbError>
    {
        let artist = artist.to_string();
        let (role, role_words) = kind.role_columns();
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                person_album_window_read(&artist, &role, &role_words, window)
            })
            .process(|window, rows| {
                let rows = rows
                    .into_iter()
                    .map(|(card, key)| Ok((appearance_of(card)?, key)))
                    .collect::<Result<_, DbError>>()?;
                Ok(WindowRead { window: window.clone(), rows })
            })
    }

    /// Follow how many albums the section `kind` of `artist`'s page lists.
    pub fn subscribe_person_album_count(
        &self,
        artist: &str,
        kind: &PersonSectionKind,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        let (role, role_words) = kind.role_columns();
        self.store
            .subscribe_row(PersonAlbumCountParams { artist: artist.to_string(), role, role_words })
            .process(|row| list_count(row.entries))
    }

    /// Follow how many albums of the section `kind` come before the row at a
    /// key; the caller changes the key on the same query.
    pub fn subscribe_person_album_position(
        &self,
        artist: &str,
        kind: &PersonSectionKind,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        let artist = artist.to_string();
        let (role, role_words) = kind.role_columns();
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                let [order_key_0, order_key_1, order_key_2] = album_key_values(key)?;
                Ok(PersonAlbumsBeforeParams {
                    artist: artist.clone(),
                    role: role.clone(),
                    role_words: role_words.clone(),
                    order_key_0,
                    order_key_1,
                    order_key_2,
                })
            })
            .process(|_, rows| {
                list_count(exactly_one::<PersonAlbumsBeforeParams, _>(rows)?.entries)
            })
    }

    /// The key of the album at `position` of the section `kind`, or of its
    /// last when it ends before it; `None` for an empty section.
    pub async fn person_album_key_at(
        &self,
        artist: &str,
        kind: &PersonSectionKind,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let (role, role_words) = kind.role_columns();
        let statement = PersonAlbumKeyAtParams {
            artist: artist.to_string(),
            role,
            role_words,
            index: bae_store::list_windows::sql_bound(position),
        };
        self.store
            .read(move |sql| {
                Ok(statement_optional(&sql, &statement)?.map(|row| {
                    OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2])
                }))
            })
            .await
    }
}

/// The three values an album section's order `key` holds.
fn album_key_values(key: &OrderKey) -> Result<[SortValue; 3], DbError> {
    key.values_array()
        .ok_or_else(|| DbError::unreadable("a person page's album key", key.values().len()))
}

/// The read of the `window` of an album section, each card with its key.
fn person_album_window_read(
    artist: &str,
    role: &Option<String>,
    role_words: &Option<String>,
    window: &ListWindow,
) -> Result<coven::ReadAs<(AlbumCardRow, OrderKey)>, DbError> {
    let (artist, role, role_words) = (artist.to_string(), role.clone(), role_words.clone());
    let limit = bae_store::list_windows::sql_bound(window.limit);
    Ok(match &window.from {
        None => {
            coven::ReadAs::new(PersonAlbumTopParams { artist, role, role_words, limit }, |row| {
                (row.card, OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2]))
            })
        }
        Some(from) => {
            let [order_key_0, order_key_1, order_key_2] = album_key_values(from)?;
            coven::ReadAs::new(
                PersonAlbumWindowParams {
                    artist,
                    role,
                    role_words,
                    order_key_0,
                    order_key_1,
                    order_key_2,
                    limit,
                },
                |row| {
                    (
                        row.card,
                        OrderKey::new(vec![row.order_key_0, row.order_key_1, row.order_key_2]),
                    )
                },
            )
        }
    })
}

/// The kind of section an entry is.
pub(crate) fn section_kind_of(entry: &SectionEntry) -> Result<PersonSectionKind, DbError> {
    section_kind_from(&entry.kind, entry.role.as_deref(), entry.role_words.as_deref())
}

/// The kind of section its columns name.
pub fn section_kind_from(
    kind: &str,
    role: Option<&str>,
    role_words: Option<&str>,
) -> Result<PersonSectionKind, DbError> {
    Ok(match (kind, role) {
        ("albums", None) => PersonSectionKind::Albums,
        ("works", None) => PersonSectionKind::Works,
        ("members", None) => PersonSectionKind::Members,
        ("member_of", None) => PersonSectionKind::MemberOf,
        ("role", Some(role)) => {
            let credited = CreditedAs::from_columns(role, role_words.map(str::to_owned), "[]")
                .map_err(|error| DbError::unreadable("a person page's role", error))?;
            PersonSectionKind::Role(credited.role)
        }
        _ => return Err(DbError::unreadable("a person page's section", kind.to_owned())),
    })
}
