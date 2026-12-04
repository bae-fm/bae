//! One library artist or label merged into another, as a write does on
//! finding one catalog id on several: the survivor takes the absorbed one's
//! catalog ids and its bio and links in each language where the survivor has
//! none, and the absorbed one stays, recorded as merged into the
//! survivor (`artist_merges`, `label_merges`). Neither row is deleted and no
//! credit or release label changes its artist: credits and release labels may
//! name the absorbed one, and every read shows the survivor. An absorbed
//! artist's own name stays printed as one of its other names.

use super::*;
use bae_store::WriteStatements as _;

/// An artist merged into another, with the catalog ids the survivor takes
/// where it holds none of that catalog.
pub(crate) struct ArtistMerge<'a> {
    pub survivor: &'a str,
    pub absorbed: &'a str,
    pub discogs_artist_id: Option<&'a str>,
    pub musicbrainz_artist_id: Option<&'a str>,
    /// The sort name the survivor takes where it has none.
    pub sort_name: Option<&'a str>,
}

// The pictures kept for the artist `from` become the artist `to`'s.
coven::write!(
    MoveArtistPictures(to: &'p str, from: &'p str),
    r#"
    WITH next(place) AS MATERIALIZED (
        SELECT COALESCE(MAX(kept.position) + 1, 0)
        FROM artist_images AS kept
        WHERE kept.artist_id = :to)
    UPDATE artist_images SET artist_id = :to, position = position + (SELECT place FROM next)
    WHERE artist_id = :from
"#
);

// The main picture of the artist `from` becomes the artist `to`'s when `to`
// has none.
coven::write!(
    MoveMainPicture(to: &'p str, from: &'p str),
    r#"
    INSERT INTO artist_main_pictures (id, picture_id)
    SELECT :to, picture_id FROM artist_main_pictures WHERE id = :from
    ON CONFLICT (id) DO NOTHING
"#
);

coven::write!(
    DeleteMainPicture(artist: &'p str),
    "DELETE FROM artist_main_pictures WHERE id = :artist"
);

coven::write!(
    MoveArtistMerges(survivor: &'p str, absorbed: &'p str),
    "UPDATE artist_merges SET into_artist_id = :survivor WHERE into_artist_id = :absorbed"
);

coven::write!(
    InsertArtistMerge(absorbed: &'p str, survivor: &'p str),
    "INSERT INTO artist_merges (id, into_artist_id) VALUES (:absorbed, :survivor)"
);

// The survivor `to` gets a text row in each language the absorbed artist
// `from` has one and it lacks.
coven::write!(
    AddArtistTextRows(to: &'p str, from: &'p str),
    r#"
    INSERT INTO artist_texts (artist_id, language)
    SELECT :to, absorbed.language FROM artist_texts AS absorbed WHERE absorbed.artist_id = :from
    ON CONFLICT (artist_id, language) DO NOTHING
"#
);

// The survivor `to` takes the bio of the absorbed artist `from` in each
// language where it has no bio.
coven::write!(
    FillArtistBios(to: &'p str, from: &'p str),
    r#"
    UPDATE artist_texts SET
        bio = (SELECT absorbed.bio FROM artist_texts AS absorbed
               WHERE absorbed.artist_id = :from AND absorbed.language = artist_texts.language),
        bio_source = (SELECT absorbed.bio_source FROM artist_texts AS absorbed
                      WHERE absorbed.artist_id = :from AND absorbed.language = artist_texts.language)
    WHERE artist_id = :to AND bio IS NULL
"#
);

// The survivor `to` takes the source of the links of the absorbed artist
// `from` in each language where it is about to take the links.
coven::write!(
    TakeLinksSources(to: &'p str, from: &'p str),
    r#"
    UPDATE artist_texts SET links_source = (
        SELECT absorbed.links_source FROM artist_texts AS absorbed
        WHERE absorbed.artist_id = :from AND absorbed.language = artist_texts.language)
    WHERE artist_id = :to
      AND NOT EXISTS (SELECT 1 FROM artist_links AS kept
                      WHERE kept.artist_id = :to AND kept.language = artist_texts.language)
      AND EXISTS (SELECT 1 FROM artist_links AS taken
                  WHERE taken.artist_id = :from AND taken.language = artist_texts.language)
"#
);

// The links of the absorbed artist `from` become the survivor `to`'s in each
// language where it has no link.
coven::write!(
    MoveArtistLinks(to: &'p str, from: &'p str),
    r#"
    UPDATE artist_links SET artist_id = :to
    WHERE artist_id = :from
      AND NOT EXISTS (SELECT 1 FROM artist_links AS kept
                      WHERE kept.artist_id = :to AND kept.language = artist_links.language)
"#
);

// The absorbed artist `from` keeps no texts once the survivor took what it
// lacked, and every read shows the survivor's.
coven::write!(
    DeleteArtistTexts(artist: &'p str),
    "DELETE FROM artist_texts WHERE artist_id = :artist"
);

// The artists shown as the absorbed artist `from`, itself and those merged
// into it earlier, each with the name of `from`, which their credits that link
// none print.
coven::read!(
    writer ArtistsShownAs(from: String) {
        artist_id: String,
        name: String,
        name_key: String,
        created_at: String,
    },
    r#"
    SELECT shown.artist_id, absorbed.name, absorbed.name_key, absorbed.created_at
    FROM artist_shown_as AS shown
    JOIN artists AS absorbed ON absorbed.id = :from
    WHERE shown.shown_artist_id = :from
    ORDER BY shown.artist_id
"#
);

// The credits of `album_artists` of the artist `artist` that link no printed name
// link the name keyed `key`.
coven::write!(
    LinkNameInAlbumArtists(artist: &'p str, key: &'p str),
    "UPDATE album_artists SET credit_key = :key WHERE artist_id = :artist AND credit_key IS NULL"
);

// The credits of `track_artists` of the artist `artist` that link no printed name
// link the name keyed `key`.
coven::write!(
    LinkNameInTrackArtists(artist: &'p str, key: &'p str),
    "UPDATE track_artists SET credit_key = :key WHERE artist_id = :artist AND credit_key IS NULL"
);

// The credits of `release_artist_roles` of the artist `artist` that link no printed name
// link the name keyed `key`.
coven::write!(
    LinkNameInReleaseArtistRoles(artist: &'p str, key: &'p str),
    "UPDATE release_artist_roles SET credit_key = :key WHERE artist_id = :artist AND credit_key IS NULL"
);

// The credits of `track_artist_roles` of the artist `artist` that link no printed name
// link the name keyed `key`.
coven::write!(
    LinkNameInTrackArtistRoles(artist: &'p str, key: &'p str),
    "UPDATE track_artist_roles SET credit_key = :key WHERE artist_id = :artist AND credit_key IS NULL"
);

// The credits of `work_artists` of the artist `artist` that link no printed name
// link the name keyed `key`.
coven::write!(
    LinkNameInWorkArtists(artist: &'p str, key: &'p str),
    "UPDATE work_artists SET credit_key = :key WHERE artist_id = :artist AND credit_key IS NULL"
);

/// Make the name of `absorbed` one of the printed names of each artist shown
/// as it, itself and those merged into it earlier, so the credits of each
/// that linked none go on printing it, unless it folds to the survivor's own
/// name, which prints the same.
fn keep_names_of_absorbed(
    conn: &WriteContext<'_>,
    survivor: &str,
    absorbed: &str,
) -> Result<(), DbError> {
    let kept = super::artist_credit_names::own_name_key_on(conn, survivor)?.unwrap_or_else(|| {
        panic!("a merge names artist {survivor}, which the write does not hold")
    });
    let shown =
        bae_store::statement_rows(conn, &ArtistsShownAsParams { from: absorbed.to_owned() })?;
    for artist in shown {
        let name = crate::credits::CreditName { key: artist.name_key, name: artist.name };
        let linked = super::artist_credit_names::settle_credit_name_beside(
            conn,
            &artist.artist_id,
            &kept,
            &name,
            &artist.created_at,
        )?;
        let Some(key) = linked else { continue };
        let (artist, key) = (artist.artist_id.as_str(), key.as_str());
        conn.run(&LinkNameInAlbumArtistsParams { artist, key })?;
        conn.run(&LinkNameInTrackArtistsParams { artist, key })?;
        conn.run(&LinkNameInReleaseArtistRolesParams { artist, key })?;
        conn.run(&LinkNameInTrackArtistRolesParams { artist, key })?;
        conn.run(&LinkNameInWorkArtistsParams { artist, key })?;
    }
    Ok(())
}

/// Merge `merge.absorbed` into `merge.survivor` inside the caller's write.
/// The survivor keeps the pictures of both, their rows naming the same coven
/// files, so nothing is uploaded again; its main picture stays, and it takes
/// the absorbed artist's when it had none. In each language the survivor
/// keeps its own bio and links, and takes the absorbed artist's bio where it
/// has no bio and the absorbed artist's links where it has no link. The
/// name of the absorbed artist becomes one of the printed names of each artist
/// shown as it, which their credits that linked none now link, unless it folds
/// to the survivor's own name.
pub(crate) fn merge_artist_on(
    conn: &WriteContext<'_>,
    merge: &ArtistMerge<'_>,
) -> Result<(), DbError> {
    conn.run(&MoveArtistPicturesParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&MoveMainPictureParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&DeleteMainPictureParams { artist: merge.absorbed })?;
    conn.run(&AddArtistTextRowsParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&FillArtistBiosParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&TakeLinksSourcesParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&MoveArtistLinksParams { to: merge.survivor, from: merge.absorbed })?;
    conn.run(&DeleteArtistTextsParams { artist: merge.absorbed })?;
    let changed = super::write::update_artist_external_ids_row(
        conn,
        merge.survivor,
        merge.discogs_artist_id,
        merge.musicbrainz_artist_id,
        merge.sort_name,
    )?;
    // The survivor is an artist this write read, and its id names one row.
    assert_eq!(changed, 1, "an artist merge updates exactly its surviving artist");
    keep_names_of_absorbed(conn, merge.survivor, merge.absorbed)?;
    // A chain that ended at the absorbed artist now ends at the survivor.
    conn.run(&MoveArtistMergesParams { survivor: merge.survivor, absorbed: merge.absorbed })?;
    conn.run(&InsertArtistMergeParams { absorbed: merge.absorbed, survivor: merge.survivor })?;
    Ok(())
}

/// A label merged into another, with the catalog ids the survivor takes
/// where it holds none of that catalog.
pub(crate) struct LabelMerge<'a> {
    pub survivor: &'a str,
    pub absorbed: &'a str,
    pub discogs_label_id: Option<&'a str>,
    pub musicbrainz_label_id: Option<&'a str>,
}

coven::write!(
    FillLabelIds(
        id: &'p str,
        musicbrainz_label_id: Option<&'p str>,
        discogs_label_id: Option<&'p str>,
    ),
    r#"
    UPDATE labels SET
        musicbrainz_label_id = COALESCE(musicbrainz_label_id, :musicbrainz_label_id),
        discogs_label_id = COALESCE(discogs_label_id, :discogs_label_id)
    WHERE id = :id
"#
);

coven::write!(
    MoveLabelMerges(survivor: &'p str, absorbed: &'p str),
    "UPDATE label_merges SET into_label_id = :survivor WHERE into_label_id = :absorbed"
);

coven::write!(
    InsertLabelMerge(absorbed: &'p str, survivor: &'p str),
    "INSERT INTO label_merges (id, into_label_id) VALUES (:absorbed, :survivor)"
);

/// Merge `merge.absorbed` into `merge.survivor` inside the caller's write.
pub(crate) fn merge_label_on(
    conn: &WriteContext<'_>,
    merge: &LabelMerge<'_>,
) -> Result<(), DbError> {
    let changed = conn.run(&FillLabelIdsParams {
        id: merge.survivor,
        musicbrainz_label_id: merge.musicbrainz_label_id,
        discogs_label_id: merge.discogs_label_id,
    })?;
    // The survivor is a label this write read, and its id names one row.
    assert_eq!(changed, 1, "a label merge updates exactly its surviving label");
    // A chain that ended at the absorbed label now ends at the survivor.
    conn.run(&MoveLabelMergesParams { survivor: merge.survivor, absorbed: merge.absorbed })?;
    conn.run(&InsertLabelMergeParams { absorbed: merge.absorbed, survivor: merge.survivor })?;
    Ok(())
}

// Each label merge row: the absorbed label and the label it was merged into,
// by absorbed id.
#[cfg(test)]
coven::read!(
    writer LabelMergeRows,
    "SELECT merge.id, merge.into_label_id FROM label_merges AS merge ORDER BY merge.id"
);

// Each merged artist and the survivor of its merges, by merged id.
#[cfg(test)]
coven::read!(
    writer MergedArtistSurvivors { artist_id: String, survivor_id: String },
    r#"
    SELECT survivor.artist_id, survivor.survivor_id
    FROM merged_artist_survivors AS survivor ORDER BY survivor.artist_id
"#
);

// Each merged label and the survivor of its merges, by merged id.
#[cfg(test)]
coven::read!(
    writer MergedLabelSurvivors { label_id: String, survivor_id: String },
    r#"
    SELECT survivor.label_id, survivor.survivor_id
    FROM merged_label_survivors AS survivor ORDER BY survivor.label_id
"#
);

// Each label and the label it shows as, by label id.
#[cfg(test)]
coven::read!(
    writer LabelsShownAs,
    r#"
    SELECT shown.label_id, shown.shown_label_id
    FROM label_shown_as AS shown ORDER BY shown.label_id
"#
);

// How many artist merge rows the library holds.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    writer ArtistMergeCount { merges: i64 },
    "SELECT COUNT(*) AS merges FROM artist_merges AS merge"
);

// How many artists hold the Discogs id `:discogs`.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    writer ArtistsHoldingDiscogsId(discogs: String) { holding: i64 },
    r#"
    SELECT COUNT(*) AS holding FROM artists AS artist
    WHERE artist.discogs_artist_id = :discogs
"#
);

#[cfg(test)]
#[path = "identity_merges_tests.rs"]
mod tests;
