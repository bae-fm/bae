//! A person's page (§2.3): its header, the sections it has with their counts,
//! and each section's window of rows. Every read answers for the person
//! whatever they did: an artist or composer, or anyone credited on a role.
//! The works come from a composer page's rows (`composer_detail.sql`), the
//! albums from the albums an artist's credits list (`album_artist_link`) and
//! the role sections from the credits of releases and tracks.

use super::*;
use crate::album::{AlbumAppearanceRow, AlbumCardRow, PersonAlbumsParams, PersonRoleAlbumsParams};
use crate::album_detail::AlbumAppearance;
use bae_records::credits::ArtistCreditName;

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

/// A role of a credit: `role` is a `CreditRoleKind` key, or 'performer',
/// 'instrument', 'voice' or 'stated', and `role_words` what those say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonRole {
    pub role: String,
    pub role_words: Option<String>,
}

/// One section of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonSectionKind {
    Albums,
    Works,
    /// The albums the person holds this role on.
    Role(PersonRole),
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

// The rows of the works of the artist `artist` shows as, each credited work
// under every work it is part of, at the places from `offset`, at most
// `limit`.
coven::read!(
    writer PersonWorks(artist: String, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM composer_detail_row AS listing
    CROSS JOIN @crate::composer_detail::ComposerPageEntry AS shown
            ON shown.row_entry = listing.entry
    WHERE listing.artist_id = (
              SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
    ORDER BY listing.section, listing.group_title_sort_key, listing.sort_group_album, listing.sort_group_order, listing.group_id, listing.sort_place, listing.sort_title, listing.sort_position, listing.item_id
    LIMIT :limit OFFSET :offset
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

    /// Follow the rows of the section `kind` of `artist`'s page at `page`.
    pub fn subscribe_person_section_rows(
        &self,
        artist: &str,
        kind: PersonSectionKind,
        page: ListPage,
    ) -> coven::LiveQuery<crate::ListRows, bae_store::DbError> {
        match kind {
            PersonSectionKind::Albums => self.subscribe_person_albums(artist, page),
            PersonSectionKind::Works => self.subscribe_person_works(artist, page),
            PersonSectionKind::Role(role) => self.subscribe_person_role_albums(artist, role, page),
        }
    }

    /// Follow the albums of `artist`'s *Albums* section at `page`.
    pub fn subscribe_person_albums(
        &self,
        artist: &str,
        page: ListPage,
    ) -> coven::LiveQuery<crate::ListRows, bae_store::DbError> {
        let statement = PersonAlbumsParams {
            artist: artist.to_string(),
            offset: bae_store::list_windows::sql_bound(page.offset),
            limit: bae_store::list_windows::sql_bound(page.limit),
        };
        self.store
            .subscribe(statement)
            .process(|rows| album_rows(rows.into_iter().map(|row| row.card)))
    }

    /// Follow the albums of the section of `artist`'s page for `role` at
    /// `page`.
    pub fn subscribe_person_role_albums(
        &self,
        artist: &str,
        role: PersonRole,
        page: ListPage,
    ) -> coven::LiveQuery<crate::ListRows, bae_store::DbError> {
        let statement = PersonRoleAlbumsParams {
            artist: artist.to_string(),
            role: role.role,
            role_words: role.role_words,
            offset: bae_store::list_windows::sql_bound(page.offset),
            limit: bae_store::list_windows::sql_bound(page.limit),
        };
        self.store
            .subscribe(statement)
            .process(|rows| album_rows(rows.into_iter().map(|row| row.card)))
    }

    /// Follow the rows of `artist`'s *Works* section at `page`.
    pub fn subscribe_person_works(
        &self,
        artist: &str,
        page: ListPage,
    ) -> coven::LiveQuery<crate::ListRows, bae_store::DbError> {
        let statement = PersonWorksParams {
            artist: artist.to_string(),
            offset: bae_store::list_windows::sql_bound(page.offset),
            limit: bae_store::list_windows::sql_bound(page.limit),
        };
        self.store.subscribe(statement).process(|rows| {
            let rows: Vec<DbComposerDetailRow> = rows
                .into_iter()
                .map(|row| crate::composer_detail::row_of_entry(row.shown))
                .collect::<Result<_, _>>()?;
            Ok(crate::composer_detail::composer_detail_rows(rows))
        })
    }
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
            PersonSectionKind::Role(PersonRole { role, role_words: row.role_words })
        }
        _ => return Err(DbError::unreadable("a person page's section", row.kind)),
    };
    Ok(PersonSection { kind, count: list_count(row.entries)? })
}

/// Album tiles as a page's section lists them.
fn album_rows(cards: impl Iterator<Item = AlbumCardRow>) -> Result<crate::ListRows, DbError> {
    let albums = cards
        .map(|card| {
            AlbumAppearanceRow::of(card, None)?.process(false).map(AlbumAppearance::from_raw)
        })
        .collect::<Result<_, DbError>>()?;
    Ok(crate::ListRows::Albums(albums))
}
