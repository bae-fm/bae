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
}

/// The row of the *Works* section that a composer page row is. A row of the
/// section's reads is always a work, since they list the page's works part
/// alone.
fn person_work_of(row: DbComposerDetailRow) -> Result<PersonWork, DbError> {
    match row.item {
        DbComposerDetailItem::Work { work, part } => Ok(PersonWork { id: row.entry, work, part }),
        DbComposerDetailItem::ReleaseCredit(_) | DbComposerDetailItem::TrackCredit(_) => {
            Err(DbError::unreadable("a person page's works row", row.entry))
        }
    }
}

/// One delivery of the *Works* section's window as the page shows it.
pub fn resolve_person_works_window(read: WindowRead<PersonWork>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, crate::ListRows::PersonWorks)
}

/// What a person's page shows above its sections.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonHead {
    /// The artist the page shows: the survivor of the asked artist's merges.
    pub artist: DbArtist,
    /// The main picture; `None` when the person has none or its file has
    /// no version yet.
    pub picture: Option<bae_records::ImageRef>,
    /// The printed names under the person's name ("Also credited as"), each
    /// with the key an edit renames or removes it by; `None` when their
    /// credits print no other name.
    pub also_credited_as: Option<Vec<bae_records::credits::CreditName>>,
    /// The catalog records the person links, one in each catalog.
    pub linked: Vec<bae_records::LinkedRecord>,
    /// The catalogs the person links no record in, which the editor offers
    /// **`Link <catalog>…`** for.
    pub unlinked: Vec<bae_catalogs::catalog::LookupCatalog>,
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

/// A section a page has, and how many tiles or rows it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonSection {
    pub kind: PersonSectionKind,
    /// How many tiles or rows the section lists: albums for an *Albums* or a
    /// role section, works (not their parts) for *Works*, people for *Members*
    /// and *Member of*.
    pub count: u64,
    /// How many of them the page shows before **See all**: the first of them.
    /// For *Works* it counts rows, which include the parts beneath each work:
    /// the rows that cover the first `WORK_ROWS_SHOWN` works with their
    /// parts.
    pub shown: u64,
    /// Whether the section lists more than the page shows, so its heading
    /// offers **See all**.
    pub shows_see_all: bool,
}

/// How many rows of tiles an *Albums* or a role section shows.
const TILE_ROWS_SHOWN: u64 = 2;
/// How many works the *Works* section shows, and how many rows *Members* and
/// *Member of* show.
const WORK_ROWS_SHOWN: u64 = 5;

// The pictures kept for the artist `artist` shows as, in the order they were
// kept.
coven::read!(
    writer PersonPictures(artist: String),
    r#"
    SELECT kept.*
    FROM @bae_records::records::artist_pictures::KeptArtistPicture AS kept
    WHERE kept.picture_artist = (
              SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
    ORDER BY kept.picture_position, kept.picture_id
"#
);

// The picture `picture` kept for the artist `artist` shows as; no row when
// the artist keeps no such picture.
coven::read!(
    writer PersonPicture(artist: String, picture: String),
    r#"
    SELECT kept.*
    FROM @bae_records::records::artist_pictures::KeptArtistPicture AS kept
    WHERE kept.picture_id = :picture
      AND kept.picture_artist = (
              SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
"#
);

// How many pictures are kept for the artist `artist` shows as.
coven::read!(
    writer PersonPicturesCount(artist: String) { pictures: i64 },
    r#"
    SELECT COUNT(*) AS pictures
    FROM @bae_records::records::artist_pictures::KeptArtistPicture AS kept
    WHERE kept.picture_artist = (
              SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
"#
);

// For each address in the JSON list `urls`, in its order, whether a picture
// kept for the artist `artist` copies the source picture at it.
coven::read!(
    writer SourcePicturesKept(artist: String, urls: String) { kept: bool },
    r#"
    SELECT EXISTS (
               SELECT 1
               FROM @bae_records::records::artist_pictures::KeptArtistPicture AS kept
               WHERE kept.picture_artist = (
                         SELECT asked.shown_artist_id
                         FROM @bae_records::records::browse_fragments::ShownArtist AS asked
                         WHERE asked.artist_id = :artist)
                 AND kept.picture_origin_url = asked_url.value) AS kept
    FROM json_each(:urls) AS asked_url
    ORDER BY asked_url.key
"#
);

// Whether a picture kept for the artist `artist` shows as copies the source
// picture at `url`; no row for an artist the library doesn't hold.
coven::read!(
    writer SourcePictureKept(artist: String, url: String) { kept: bool },
    r#"
    SELECT EXISTS (
               SELECT 1
               FROM @bae_records::records::artist_pictures::KeptArtistPicture AS kept
               WHERE kept.picture_artist = asked.shown_artist_id
                 AND kept.picture_origin_url = :url) AS kept
    FROM @bae_records::records::browse_fragments::ShownArtist AS asked
    WHERE asked.artist_id = :artist
"#
);

/// The pictures kept for a person, in the order they were kept, and how many
/// there are.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptPersonPictures {
    pub pictures: Vec<bae_records::records::artist_pictures::KeptPicture>,
    pub count: u64,
}

// How many rows of the Works list of the artist `artist` shows as cover its
// first `works` works with the parts beneath them, in the list's order.
coven::read!(
    writer PersonWorksWindow(artist: String, works: i64) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM composer_detail_row AS listing
    WHERE listing.artist_id = (SELECT asked.shown_artist_id
              FROM @bae_records::records::browse_fragments::ShownArtist AS asked
              WHERE asked.artist_id = :artist)
      AND listing.section = 0
      AND listing.group_id IN (
          SELECT first.group_id
          FROM composer_detail_row AS first
          WHERE first.artist_id = listing.artist_id AND first.section = 0 AND first.place = 0
          ORDER BY first.group_title_sort_key, first.group_id
          LIMIT :works)
"#
);

// The text the artist `artist` shows as keeps in the language the page shows:
// the library language equal to the device's tag, else the first with its
// primary subtag, else the library's first. No row when the person keeps
// nothing in it.
coven::read!(
    writer PersonShownTextRow(artist: String, device: String),
    r#"
    SELECT shown.*
    FROM @bae_records::records::person_edit::ShownArtistText AS shown
    WHERE shown.text_asked_artist = :artist
      AND shown.text_language = COALESCE(
          (SELECT language.language_code
           FROM @bae_people::people::library_languages::LibraryLanguage AS language
           WHERE language.language_code = :device),
          (SELECT language.language_code
           FROM @bae_people::people::library_languages::LibraryLanguage AS language
           WHERE CASE WHEN instr(language.language_code, '-') > 0
                      THEN substr(language.language_code, 1, instr(language.language_code, '-') - 1)
                      ELSE language.language_code END
               = CASE WHEN instr(:device, '-') > 0
                      THEN substr(:device, 1, instr(:device, '-') - 1)
                      ELSE :device END
           ORDER BY language.language_position
           LIMIT 1),
          (SELECT language.language_code
           FROM @bae_people::people::library_languages::LibraryLanguage AS language
           ORDER BY language.language_position
           LIMIT 1))
"#
);

/// The bio and links a page shows, in the language it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonShownText {
    pub bio: Option<bae_records::PersonBio>,
    /// `None` when the shown language has no links.
    pub links: Option<Vec<bae_types::person_link::PersonLink>>,
}

// The artist `artist` shows as, and the one `also` shows as when it is given,
// any artist the library holds, each with its other printed names and the
// version of its picture; no row for an artist the library doesn't hold.
coven::read!(
    writer PersonHeadRow(artist: String, also: Option<String>),
    r#"
    SELECT artist.*, names.*, image.*
    FROM @bae_records::records::browse_fragments::ShownArtist AS asked
    JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
      ON artist.artist_id = asked.shown_artist_id
    JOIN @bae_records::records::artist_credit_names::ArtistOtherNames AS names
      ON names.names_artist_id = asked.shown_artist_id
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = asked.shown_artist_id
    WHERE asked.artist_id = :artist OR asked.artist_id = :also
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
        item_holder: String,
        item_kind: String,
        item_role: Option<String>,
        item_role_words: Option<String>,
        item_rank: i64,
        item_id: String
    },
    r#"
    SELECT link.artist_id AS item_holder, 'albums' AS item_kind, NULL AS item_role,
           NULL AS item_role_words, 0 AS item_rank, link.album_id AS item_id
    FROM album_artist_link AS link
    UNION ALL
    SELECT listing.artist_id, 'works', NULL, NULL, 1, listing.item_id
    FROM composer_detail_row AS listing
    WHERE listing.section = 0 AND listing.place = 0
    UNION ALL
    SELECT edge.shown_band, 'members', NULL, NULL, 2, edge.shown_member
    FROM @bae_records::records::artist_members::ShownMembership AS edge
    UNION ALL
    SELECT edge.shown_member, 'member_of', NULL, NULL, 3, edge.shown_band
    FROM @bae_records::records::artist_members::ShownMembership AS edge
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
    PersonSectionRow {
        section_holder: String,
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

// The sections of the page of the artist `artist` shows as, in the page's
// order.
coven::read!(
    writer PersonSections(artist: String),
    r#"
    SELECT section.*
    FROM @bae_records::records::browse_fragments::ShownArtist AS asked
    JOIN @crate::person_page::PersonSectionRow AS section
      ON section.section_holder = asked.shown_artist_id
    WHERE asked.artist_id = :artist
    ORDER BY section.section_rank, section.section_role, section.section_role_words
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
                    also: None,
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<PersonHeadRowParams, _>(rows))
                    .transpose()?
                    .flatten();
                row.map(|row| person_head_of(row.artist, row.names, row.image)).transpose()
            })
    }

    /// Follow the sections the page of `artist` has, each with its count and
    /// how many of its tiles or rows the page shows, for a page that fits
    /// `tiles_per_row` tiles in a row of tiles.
    pub fn subscribe_person_sections(
        &self,
        artist: &str,
        tiles_per_row: u64,
    ) -> coven::LiveQuery<Vec<PersonSection>, bae_store::DbError> {
        let reads = coven::Both(
            PersonSectionsParams { artist: artist.to_string() },
            PersonWorksWindowParams { artist: artist.to_string(), works: WORK_ROWS_SHOWN as i64 },
        );
        self.store.subscribe(reads).process(move |(sections, works)| {
            let works_rows = list_count(exactly_one::<PersonWorksWindowParams, _>(works)?.entries)?;
            sections
                .into_iter()
                .map(|row| person_section_of(section_entry_of(row).1, tiles_per_row, works_rows))
                .collect()
        })
    }

    /// The catalog records the page of `artist` links, read once; `None` for
    /// an artist the library doesn't hold.
    pub async fn person_linked_records(
        &self,
        artist: &str,
    ) -> Result<Option<Vec<bae_records::LinkedRecord>>, bae_store::DbError> {
        let rows = self
            .store
            .read_rows(PersonHeadRowParams { artist: artist.to_string(), also: None })
            .await?;
        at_most_one::<PersonHeadRowParams, _>(rows)?
            .map(|row| person_head_of(row.artist, row.names, row.image).map(|head| head.linked))
            .transpose()
    }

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
    ) -> coven::LiveQuery<crate::ListCount, bae_store::DbError> {
        self.store
            .subscribe_row(crate::composer_detail::ComposerPageLengthParams {
                artist: artist.to_string(),
                max_section: crate::composer_detail::PageParts::WorksOnly.max_section(),
            })
            .process(|row| {
                Ok(crate::ListCount {
                    rows: list_count(row.entries)?,
                    items: list_count(row.works)?,
                    extra: crate::ListCountExtra::None,
                })
            })
    }

    /// Follow the pictures kept for `artist`, in the order they were kept, and
    /// how many there are.
    pub fn subscribe_person_pictures(
        &self,
        artist: &str,
    ) -> coven::LiveQuery<KeptPersonPictures, bae_store::DbError> {
        let reads = coven::Both(
            PersonPicturesParams { artist: artist.to_string() },
            PersonPicturesCountParams { artist: artist.to_string() },
        );
        self.store.subscribe(reads).process(|(rows, count)| {
            Ok(KeptPersonPictures {
                pictures: rows.into_iter().map(|row| row.kept.into_picture()).collect(),
                count: list_count(exactly_one::<PersonPicturesCountParams, _>(count)?.pictures)?,
            })
        })
    }

    /// Follow the picture `picture` kept for `artist`; none once the person
    /// keeps no such picture.
    pub fn subscribe_person_picture(
        &self,
        artist: &str,
        picture: &str,
    ) -> coven::LiveQuery<
        Option<bae_records::records::artist_pictures::KeptPicture>,
        bae_store::DbError,
    > {
        self.store
            .subscribe(PersonPictureParams {
                artist: artist.to_string(),
                picture: picture.to_string(),
            })
            .process(|rows| {
                Ok(at_most_one::<PersonPictureParams, _>(rows)?.map(|row| row.kept.into_picture()))
            })
    }

    /// Follow, for the source pictures at the addresses `initial` lists,
    /// whether a picture kept for `artist` copies each, in the list's order.
    /// The caller moves to other addresses through the request handle.
    pub fn subscribe_source_pictures_kept(
        &self,
        artist: &str,
        initial: Vec<String>,
    ) -> coven::ReconfigurableLiveQuery<Vec<String>, Vec<(String, bool)>, bae_store::DbError> {
        let artist = artist.to_string();
        self.store
            .subscribe_reconfigurable(initial, move |urls| {
                Ok(SourcePicturesKeptParams {
                    artist: artist.clone(),
                    urls: serde_json::json!(urls).to_string(),
                })
            })
            .process(|urls, rows| {
                Ok(urls.iter().cloned().zip(rows.into_iter().map(|row| row.kept)).collect())
            })
    }

    /// Follow whether a picture kept for `artist` copies the source picture at
    /// `url`.
    pub fn subscribe_source_picture_kept(
        &self,
        artist: &str,
        url: &str,
    ) -> coven::LiveQuery<bool, bae_store::DbError> {
        self.store
            .subscribe(SourcePictureKeptParams { artist: artist.to_string(), url: url.to_string() })
            .process(|rows| {
                Ok(at_most_one::<SourcePictureKeptParams, _>(rows)?.is_some_and(|row| row.kept))
            })
    }

    /// Follow the bio and links `artist`'s page shows for a device set to
    /// `device_language`, a language tag: nothing when the person keeps no text
    /// in the language the page shows. A tag that is no language is refused.
    pub fn subscribe_person_shown_text(
        &self,
        artist: &str,
        device_language: &str,
    ) -> Result<
        coven::LiveQuery<PersonShownText, bae_store::DbError>,
        bae_util::name_key::InvalidLanguage,
    > {
        let device = bae_util::name_key::NameKeys::for_language(device_language)?.tag().to_string();
        Ok(self
            .store
            .subscribe(PersonShownTextRowParams { artist: artist.to_string(), device })
            .process(|rows| {
                let Some(row) = at_most_one::<PersonShownTextRowParams, _>(rows)? else {
                    return Ok(PersonShownText { bio: None, links: None });
                };
                let text = row.shown.into_text()?;
                Ok(PersonShownText {
                    bio: text.bio,
                    links: (!text.links.is_empty()).then_some(text.links),
                })
            }))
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
}

/// One delivery of an album section's window as the page shows it.
pub fn resolve_person_album_window(read: WindowRead<DbAlbumAppearance>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::Albums(rows.into_iter().map(AlbumAppearance::from_raw).collect())
    })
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

/// The head of a person as its row's parts read.
pub(crate) fn person_head_of(
    artist: bae_records::records::browse_fragments::ArtistRecord,
    names: bae_records::records::artist_credit_names::ArtistOtherNames,
    image: Option<bae_records::records::files::ArtistImageVersion>,
) -> Result<PersonHead, DbError> {
    let (other_names, _count) = names.into_names();
    let artist = artist.into_artist()?;
    let version = image.and_then(bae_records::records::files::ArtistImageVersion::into_version);
    let also_credited_as = (!other_names.is_empty())
        .then(|| other_names.into_iter().map(|name| name.credit).collect());
    let linked = bae_records::linked_records(&artist);
    Ok(PersonHead {
        picture: bae_records::artist_image_ref(&artist.id, version),
        unlinked: bae_catalogs::catalog::LookupCatalog::ALL
            .into_iter()
            .filter(|catalog| linked.iter().all(|record| record.catalog != *catalog))
            .collect(),
        linked,
        artist,
        also_credited_as,
    })
}

/// A section's entry as its row reads, with its place in the page's order.
pub(crate) fn section_entry_of(row: PersonSectionsRow) -> (i64, SectionEntry) {
    entry_of_section(row.section)
}

/// A section's entry as the fragment's row reads, with its place in the
/// page's order.
pub(crate) fn entry_of_section(section: PersonSectionRow) -> (i64, SectionEntry) {
    (
        section.section_rank,
        SectionEntry {
            kind: section.section_kind,
            role: section.section_role,
            role_words: section.section_role_words,
            entries: section.section_entries,
        },
    )
}

/// A section as its entry reads.
pub(crate) fn person_section_of(
    entry: SectionEntry,
    tiles_per_row: u64,
    works_rows: u64,
) -> Result<PersonSection, DbError> {
    let kind = section_kind_of(&entry)?;
    let count = list_count(entry.entries)?;
    let (limit, shown) = match kind {
        PersonSectionKind::Works => (WORK_ROWS_SHOWN, works_rows),
        PersonSectionKind::Members | PersonSectionKind::MemberOf => {
            (WORK_ROWS_SHOWN, count.min(WORK_ROWS_SHOWN))
        }
        PersonSectionKind::Albums | PersonSectionKind::Role(_) => {
            let limit = TILE_ROWS_SHOWN.saturating_mul(tiles_per_row);
            (limit, count.min(limit))
        }
    };
    Ok(PersonSection { kind, count, shown, shows_see_all: count > limit })
}

/// The kind of section an entry is.
pub(crate) fn section_kind_of(entry: &SectionEntry) -> Result<PersonSectionKind, DbError> {
    section_kind_from(&entry.kind, entry.role.as_deref(), entry.role_words.as_deref())
}

/// The kind of section its columns name.
pub(crate) fn section_kind_from(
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
