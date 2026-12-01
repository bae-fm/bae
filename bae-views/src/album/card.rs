//! An album's card, which the album grid and an artist's page show, and the
//! albums of an artist's page.

use super::*;
use bae_records::records::query::AlbumSummaryRow;
use bae_store::list_windows::SortValue;
use bae_store::statement_optional;
use bae_types::credits::CreditLine;

// Each album's card: its summary, and whether another device alone holds the
// audio of its primary release.
coven::fragment!(
    AlbumCardRow { primary_release_unplayable: bool },
    r#"
    SELECT summary.*,
           EXISTS (SELECT 1
                   FROM @bae_records::release_storage::ReleaseStorage AS storage
                   WHERE storage.release_id = summary.primary_release
                     AND storage.audio_elsewhere_device IS NOT NULL)
               AS primary_release_unplayable
    FROM @bae_records::records::fragments::AlbumSummary AS summary
"#
);

// The cards of the albums the credits of the artist `artist` shows as show,
// in its page's order: by year, an unknown year after every year, then by
// title and id, which `album_artist_link`'s artist page index holds, so the
// read sorts nothing.
coven::read!(
    writer ArtistAlbums(artist: String),
    r#"
    SELECT card.*
    FROM album_artist_link AS link
    CROSS JOIN @crate::album::card::AlbumCardRow AS card ON card.summary_album_id = link.album_id
    WHERE link.artist_id = (
        SELECT shown.shown_artist_id
        FROM @bae_records::records::browse_fragments::ShownArtist AS shown
        WHERE shown.artist_id = :artist)
    ORDER BY link.sort_year, link.title_sort_key, link.album_id
"#
);

// The albums of one section of a person's page, for the artist `artist` shows
// as: with no `role`, the albums its credits list (`album_artist_link`), else
// the albums it holds `role` with `role_words` on. The section's order is the
// album grid's by year, an unknown year last, then title and id. Each arm
// reads only when its `role` test holds.
coven::fragment!(
    PersonSectionAlbum(artist: String, role: Option<String>, role_words: Option<String>) {
        member_album: String
    },
    r#"
    SELECT link.album_id AS member_album
    FROM album_artist_link AS link
    WHERE :role IS NULL
      AND link.artist_id = (
          SELECT shown.shown_artist_id
          FROM @bae_records::records::browse_fragments::ShownArtist AS shown
          WHERE shown.artist_id = :artist)
    UNION ALL
    SELECT held.held_album
    FROM @bae_records::records::person_role_fragments::PersonRoleCredit AS held
    WHERE :role IS NOT NULL
      AND held.holder_id = (
          SELECT shown.shown_artist_id
          FROM @bae_records::records::browse_fragments::ShownArtist AS shown
          WHERE shown.artist_id = :artist)
      AND held.held_role = :role
      AND held.held_role_words IS :role_words
"#
);

// The cards of a person's section at or after a key of its order, at most
// `limit`, each with its key.
coven::read!(
    writer PersonAlbumWindow(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2,
           card.*
    FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN album_listing AS listing ON listing.album_id = member.member_album
    CROSS JOIN @crate::album::card::AlbumCardRow AS card ON card.summary_album_id = listing.album_id
    WHERE (listing.sort_year, listing.title_sort_key, listing.album_id)
          >= (:order_key_0, :order_key_1, :order_key_2)
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT :limit
"#
);

// [`PersonAlbumWindow`] from the section's top.
coven::read!(
    writer PersonAlbumTop(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        limit: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2,
           card.*
    FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN album_listing AS listing ON listing.album_id = member.member_album
    CROSS JOIN @crate::album::card::AlbumCardRow AS card ON card.summary_album_id = listing.album_id
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT :limit
"#
);

// How many albums a person's section lists.
coven::read!(
    writer PersonAlbumCount(artist: String, role: Option<String>, role_words: Option<String>) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN album_listing AS listing ON listing.album_id = member.member_album
"#
);

// How many albums of a person's section come before a key of its order.
coven::read!(
    writer PersonAlbumsBefore(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        order_key_0: SortValue,
        order_key_1: SortValue,
        order_key_2: SortValue
    ) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN album_listing AS listing ON listing.album_id = member.member_album
    WHERE (listing.sort_year, listing.title_sort_key, listing.album_id)
          < (:order_key_0, :order_key_1, :order_key_2)
"#
);

// The key of the album at the place `index` of a person's section, or of its
// last when the section ends before it.
coven::read!(
    writer PersonAlbumKeyAt(
        artist: String,
        role: Option<String>,
        role_words: Option<String>,
        index: i64
    ) { order_key_0: SortValue, order_key_1: SortValue, order_key_2: SortValue },
    r#"
    SELECT listing.sort_year AS order_key_0,
           listing.title_sort_key AS order_key_1,
           listing.album_id AS order_key_2
    FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS member
    JOIN album_listing AS listing ON listing.album_id = member.member_album
    ORDER BY listing.sort_year, listing.title_sort_key, listing.album_id
    LIMIT 1 OFFSET min(
        :index,
        (SELECT COUNT(*)
         FROM @crate::album::card::PersonSectionAlbum(artist: :artist, role: :role, role_words: :role_words) AS counted
         JOIN album_listing AS listed ON listed.album_id = counted.member_album) - 1)
"#
);

// The card of the album `album`, as the album grid lists it; no row for an
// album the grid doesn't list.
coven::read!(
    writer ListedAlbumCard(album: String),
    r#"
    SELECT card.*
    FROM album_listing AS listing
    CROSS JOIN @crate::album::card::AlbumCardRow AS card ON card.summary_album_id = listing.album_id
    WHERE listing.album_id = :album
"#
);

impl LibraryViews {
    /// The album `album_id` as a media browser's item shows it, read once;
    /// `None` when the album grid doesn't list it.
    pub async fn find_album_item(
        &self,
        album_id: &str,
    ) -> Result<Option<crate::album_detail::AlbumSummary>, DbError> {
        let statement = ListedAlbumCardParams { album: album_id.to_string() };
        let row: Option<DbAlbumSummary> = self
            .store
            .read(move |sql| {
                statement_optional(&sql, &statement)?
                    .map(|row| row.card.summary.into_row())
                    .transpose()
            })
            .process(|row| row.map(AlbumSummaryRow::process).transpose())
            .await?;
        Ok(row.map(crate::album_detail::AlbumSummary::from_raw))
    }
}

/// One album card as read: the album, and in a list grouped by artist, the
/// line of the album's credits that show another artist than the one whose
/// group lists it (none when it has no others).
#[derive(Clone, PartialEq)]
pub(crate) struct AlbumAppearanceRow {
    pub(crate) row: AlbumSummaryRow,
    credited_with: Option<CreditLine>,
    primary_release_unplayable: bool,
}

impl AlbumAppearanceRow {
    /// The card `card`, in a group where the album's other credits print
    /// `credited_with`.
    pub(crate) fn of(
        card: AlbumCardRow,
        credited_with: Option<CreditLine>,
    ) -> Result<Self, DbError> {
        Ok(Self {
            row: card.summary.into_row()?,
            credited_with,
            primary_release_unplayable: card.primary_release_unplayable,
        })
    }

    pub(crate) fn process(self, group_by_artist: bool) -> Result<DbAlbumAppearance, DbError> {
        let album = self.row.process()?;
        let display_artist_line =
            if group_by_artist { self.credited_with } else { Some(album.artist_line.clone()) };
        Ok(DbAlbumAppearance {
            album,
            display_artist_line,
            primary_release_unplayable: self.primary_release_unplayable,
        })
    }
}

/// The cards of an artist's page as [`ArtistAlbums`] returned them, in its
/// order.
pub(crate) fn artist_albums_of(
    rows: Vec<ArtistAlbumsRow>,
) -> Result<Vec<AlbumAppearanceRow>, DbError> {
    rows.into_iter().map(|row| AlbumAppearanceRow::of(row.card, None)).collect()
}
