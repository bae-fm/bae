//! A person's page (§2.3): its header, the sections it has with their counts,
//! and each section's window of rows. Every read answers for the person
//! whatever they did: an artist or composer, or anyone credited on a role.
//! The works come from a composer page's rows (`composer_detail.sql`), the
//! albums from the albums an artist's credits list (`album_artist_link`) and
//! the role sections from the credits of releases and tracks.

use super::*;
use crate::album::{
    AlbumAppearanceRow, AlbumCardRow, PersonAlbumCountParams, PersonAlbumKeyAtParams,
    PersonAlbumTopParams, PersonAlbumWindowParams, PersonAlbumsBeforeParams,
};
use crate::album_detail::AlbumAppearance;
use bae_records::credits::ArtistCreditName;
use bae_store::list_windows::SortValue;
use bae_store::statement_optional;
use bae_types::credit_role::{CreditRole, CreditedAs};

/// What a person's page shows above its sections.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonHead {
    /// The artist the page shows: the survivor of the asked artist's merges.
    pub artist: DbArtist,
    /// The main picture; `None` when the person has none or its file has
    /// no version yet.
    pub picture: Option<bae_records::ImageRef>,
    /// The other names the person's credits print.
    pub other_names: Vec<ArtistCreditName>,
}

/// One section of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonSectionKind {
    Albums,
    Works,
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
            Self::Albums | Self::Works => (None, None),
        }
    }
}

/// A section a page has, and how many tiles or rows it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonSection {
    pub kind: PersonSectionKind,
    pub count: u64,
}

// The artist `artist` shows as, any artist the library holds, with its
// other printed names and the version of its picture; no row for an artist
// the library doesn't hold.
coven::read!(
    writer PersonHeadRow(artist: String),
    r#"
    SELECT artist.*, names.*, image.*
    FROM @bae_records::records::browse_fragments::ShownArtist AS asked
    JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
      ON artist.artist_id = asked.shown_artist_id
    JOIN @bae_records::records::artist_credit_names::ArtistOtherNames AS names
      ON names.names_artist_id = asked.shown_artist_id
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = asked.shown_artist_id
    WHERE asked.artist_id = :artist
"#
);

// The sections of the page of the artist `artist` shows as, in the page's
// order: albums, works, then each role, musicians before production before
// the rest, with the albums or rows each lists. A section with nothing is no
// row.
coven::read!(
    writer PersonSections(artist: String) {
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        entries: i64,
        rank: i64
    },
    r#"
    WITH shown(id) AS (
        SELECT asked.shown_artist_id
        FROM @bae_records::records::browse_fragments::ShownArtist AS asked
        WHERE asked.artist_id = :artist)
    SELECT 'albums' AS kind, NULL AS role, NULL AS role_words, COUNT(*) AS entries, 0 AS rank
    FROM album_artist_link AS link
    WHERE link.artist_id = (SELECT id FROM shown)
    HAVING COUNT(*) > 0
    UNION ALL
    SELECT 'works', NULL, NULL, COUNT(*), 1
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT id FROM shown) AND listing.section = 0
    HAVING COUNT(*) > 0
    UNION ALL
    SELECT 'role', held.held_role, held.held_role_words, COUNT(DISTINCT held.held_album),
           2 + held.held_rank
    FROM @bae_records::records::person_role_fragments::PersonRoleCredit AS held
    JOIN album_listing AS listing ON listing.album_id = held.held_album
    WHERE held.holder_id = (SELECT id FROM shown)
    GROUP BY held.held_role, held.held_role_words
    ORDER BY 5, 2, 3
"#
);

// A person's *Works* section: the rows of `composer_detail_row`'s works part
// for the artist `artist` shows as, in the composer page's order. Each read
// of it names that part's rows only.
coven::read!(
    writer PersonWorkWindow(
        artist: String,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
        order_key_4: SortValue,
        order_key_5: SortValue,
        order_key_6: SortValue,
        order_key_7: SortValue,
        order_key_8: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8,
           shown.*
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id) >= (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// [`PersonWorkWindow`] from the section's top.
coven::read!(
    writer PersonWorkTop(artist: String, limit: i64) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8,
           shown.*
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit
"#
);

// How many rows a person's *Works* section lists.
coven::read!(
    writer PersonWorkCount(artist: String) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
"#
);

// How many rows of a person's *Works* section come before a key of its order.
coven::read!(
    writer PersonWorksBefore(
        artist: String,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        order_key_3: SortValue,
        order_key_4: SortValue,
        order_key_5: SortValue,
        order_key_6: SortValue,
        order_key_7: SortValue,
        order_key_8: SortValue
    ) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
      AND (listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id) < (:order_key_0, :order_key_1, :order_key_2, :order_key_3, :order_key_4, :order_key_5, :order_key_6, :order_key_7, :order_key_8)
"#
);

// The key of the row at the place `index` of a person's *Works* section, or
// of its last row when the section ends before it.
coven::read!(
    writer PersonWorkKeyAt(artist: String, index: i64) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue, order_key_3: SortValue, order_key_4: SortValue, order_key_5: SortValue, order_key_6: SortValue, order_key_7: SortValue, order_key_8: SortValue },
    r#"
    SELECT listing.section AS order_key_0,
           listing.group_title_sort_key AS order_key_1,
           listing.sort_group_album AS order_key_2,
           listing.sort_group_order AS order_key_3,
           listing.group_id AS order_key_4,
           listing.sort_place AS order_key_5,
           listing.sort_title AS order_key_6,
           listing.sort_position AS order_key_7,
           listing.item_id AS order_key_8
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM composer_detail_row AS counted
         WHERE counted.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
           AND counted.section = 0) - 1)
"#
);

impl LibraryViews {
    /// Follow the header of the page of the artist `initial` names, or none:
    /// the artist it shows as, `None` for an artist the library doesn't hold.
    /// The page moves to another person through the request handle.
    pub fn subscribe_person_head(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<PersonHead>, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |artist| {
                Ok(coven::Maybe::new(artist.clone(), |artist| PersonHeadRowParams {
                    artist: artist.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<PersonHeadRowParams, _>(rows))
                    .transpose()?
                    .flatten();
                row.map(person_head_of).transpose()
            })
    }

    /// Follow the sections the page of `artist` has, each with its count.
    pub fn subscribe_person_sections(
        &self,
        artist: &str,
    ) -> coven::LiveQuery<Vec<PersonSection>, bae_store::DbError> {
        self.store
            .subscribe(PersonSectionsParams { artist: artist.to_string() })
            .process(|rows| rows.into_iter().map(person_section_of).collect())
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
                    .map(|(card, key)| {
                        Ok((AlbumAppearanceRow::of(card, None)?.process(false)?, key))
                    })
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

    /// Follow one window of `artist`'s *Works* section: the rows from a key
    /// of its order on.
    pub fn subscribe_person_work_window(
        &self,
        artist: &str,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<
        ListWindow,
        WindowRead<DbComposerDetailRow>,
        bae_store::DbError,
    > {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                person_work_window_read(&artist, window)
            })
            .process(|window, rows| {
                let rows = rows
                    .into_iter()
                    .map(|(shown, key)| Ok((crate::composer_detail::row_of_entry(shown)?, key)))
                    .collect::<Result<_, DbError>>()?;
                Ok(WindowRead { window: window.clone(), rows })
            })
    }

    /// Follow how many rows `artist`'s *Works* section lists.
    pub fn subscribe_person_work_count(
        &self,
        artist: &str,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        self.store
            .subscribe_row(PersonWorkCountParams { artist: artist.to_string() })
            .process(|row| list_count(row.entries))
    }

    /// Follow how many rows of `artist`'s *Works* section come before the row
    /// at a key; the caller changes the key on the same query.
    pub fn subscribe_person_work_position(
        &self,
        artist: &str,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                let [order_key_0, order_key_1, order_key_2, order_key_3, order_key_4, order_key_5, order_key_6, order_key_7, order_key_8] =
                    work_key_values(key)?;
                Ok(PersonWorksBeforeParams {
                    artist: artist.clone(),
                    order_key_0,
                    order_key_1,
                    order_key_2,
                    order_key_3,
                    order_key_4,
                    order_key_5,
                    order_key_6,
                    order_key_7,
                    order_key_8,
                })
            })
            .process(|_, rows| {
                list_count(exactly_one::<PersonWorksBeforeParams, _>(rows)?.entries)
            })
    }

    /// The key of the row at `position` of `artist`'s *Works* section, or of
    /// its last row; `None` for an empty section.
    pub async fn person_work_key_at(
        &self,
        artist: &str,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let statement = PersonWorkKeyAtParams {
            artist: artist.to_string(),
            index: bae_store::list_windows::sql_bound(position),
        };
        self.store
            .read(move |sql| {
                Ok(statement_optional(&sql, &statement)?.map(|row| {
                    OrderKey::new(vec![
                        row.order_key_0,
                        row.order_key_1,
                        row.order_key_2,
                        row.order_key_3,
                        row.order_key_4,
                        row.order_key_5,
                        row.order_key_6,
                        row.order_key_7,
                        row.order_key_8,
                    ])
                }))
            })
            .await
    }
}

/// One delivery of an album section's window as the page shows it.
pub fn resolve_person_album_window(read: WindowRead<DbAlbumAppearance>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::Albums(rows.into_iter().map(AlbumAppearance::from_raw).collect())
    })
}

/// One delivery of the *Works* section's window as the page shows it.
pub fn resolve_person_work_window(read: WindowRead<DbComposerDetailRow>) -> crate::ListWindowValue {
    crate::composer_detail::resolve_composer_detail_window(read)
}

/// The three values an album section's order `key` holds.
fn album_key_values(key: &OrderKey) -> Result<[SortValue; 3], DbError> {
    <[SortValue; 3]>::try_from(key.values().to_vec())
        .map_err(|values| DbError::unreadable("a person page's album key", values))
}

/// The nine values the *Works* section's order `key` holds.
fn work_key_values(key: &OrderKey) -> Result<[SortValue; 9], DbError> {
    <[SortValue; 9]>::try_from(key.values().to_vec())
        .map_err(|values| DbError::unreadable("a person page's works key", values))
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

/// The read of the `window` of the *Works* section, each row with its key.
fn person_work_window_read(
    artist: &str,
    window: &ListWindow,
) -> Result<coven::ReadAs<(crate::composer_detail::ComposerPageEntry, OrderKey)>, DbError> {
    let artist = artist.to_string();
    let limit = bae_store::list_windows::sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = OrderKey::new(vec![
                    row.order_key_0,
                    row.order_key_1,
                    row.order_key_2,
                    row.order_key_3,
                    row.order_key_4,
                    row.order_key_5,
                    row.order_key_6,
                    row.order_key_7,
                    row.order_key_8,
                ]);
                (row.shown, key)
            })
        };
    }
    Ok(match &window.from {
        None => rows!(PersonWorkTopParams { artist, limit }),
        Some(from) => {
            let [order_key_0, order_key_1, order_key_2, order_key_3, order_key_4, order_key_5, order_key_6, order_key_7, order_key_8] =
                work_key_values(from)?;
            rows!(PersonWorkWindowParams {
                artist,
                order_key_0,
                order_key_1,
                order_key_2,
                order_key_3,
                order_key_4,
                order_key_5,
                order_key_6,
                order_key_7,
                order_key_8,
                limit,
            })
        }
    })
}

/// The head as its row reads.
fn person_head_of(row: PersonHeadRowRow) -> Result<PersonHead, DbError> {
    let (other_names, _count) = row.names.into_names();
    let artist = row.artist.into_artist()?;
    let version = row.image.and_then(bae_records::records::files::ArtistImageVersion::into_version);
    Ok(PersonHead {
        picture: bae_records::artist_image_ref(&artist.id, version),
        artist,
        other_names,
    })
}

/// A section as its row reads.
fn person_section_of(row: PersonSectionsRow) -> Result<PersonSection, DbError> {
    let kind = match (row.kind.as_str(), row.role) {
        ("albums", None) => PersonSectionKind::Albums,
        ("works", None) => PersonSectionKind::Works,
        ("role", Some(role)) => {
            let credited = CreditedAs::from_columns(&role, row.role_words, "[]")
                .map_err(|error| DbError::unreadable("a person page's role", error))?;
            PersonSectionKind::Role(credited.role)
        }
        _ => return Err(DbError::unreadable("a person page's section", row.kind)),
    };
    Ok(PersonSection { kind, count: list_count(row.entries)? })
}
