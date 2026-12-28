//! The record rows the store shares, the columns that reference coven's
//! files, and records' kinds of file with their cache budgets.

use coven::{FileColumn, Namespace, Provenance, RowIdentity, SyncedTable};

/// The person's own files of a release: audio, cue sheets, scans, logs.
pub const RELEASE_FILES_NAMESPACE: &str = "release_files";
/// A release's cover at 768 pixels, for grids and rows.
pub const COVER_BROWSE_NAMESPACE: &str = "cover_browse";
/// A release's cover at 1536 pixels, for the album panel, the full player and
/// Now Playing.
pub const COVER_LARGE_NAMESPACE: &str = "cover_large";
/// The picture a cover is made from when that picture is in no file of the
/// release: the catalog image the person picked.
pub const COVER_ORIGINALS_NAMESPACE: &str = "cover_originals";
/// A small copy of each image file of a release, which every device shows the
/// release's pictures from.
pub const RELEASE_PREVIEWS_NAMESPACE: &str = "release_previews";
/// A release's embedded pictures as the tags of its audio files hold them,
/// which only the viewer reads.
pub const EMBEDDED_PICTURES_NAMESPACE: &str = "embedded_pictures";
/// The picture bae keeps for an artist.
pub const PERSON_IMAGES_NAMESPACE: &str = "person_images";
/// The covers of albums the library lacks, each kept once a tile showed it.
pub const CATALOG_COVERS_NAMESPACE: &str = "catalog_covers";

/// The largest browse copy a cover row names, in bytes.
const COVER_BROWSE_LIMIT: u64 = bae_types::picture_step::PictureStep::S768.byte_limit();
/// The largest large copy a cover row names, in bytes.
const COVER_LARGE_LIMIT: u64 = bae_types::picture_step::PictureStep::S1536.byte_limit();

/// The kinds of file records keep, each with this device's cache budget in
/// bytes. Each namespace evicts against its own budget, so audio pressure
/// never wipes the cover cache: `release_files` takes the bulk since audio
/// dominates, and each kind of picture keeps a reserved slice. A picture
/// downloads when it is first read and stays cached until its namespace's
/// budget evicts it; pictures are not pinned.
///
/// The cover budgets: a browse copy is about 100 KB, so the 1 GiB of
/// `cover_browse` holds the copies of 10,000 albums, twice a 5,000-album
/// library's, and a device downloads a large copy (about 400 KB) only for a
/// cover shown large, so 1 GiB of `cover_large` holds about 2,500 of them. A
/// cover's original is read only by the viewer, so `cover_originals` keeps
/// 512 MiB, about 250 originals of 2 MB. A release image's preview is about
/// 30 KB, so the 1 GiB of `release_previews` holds about 35,000 of them, the
/// previews of 2,300 releases with 15 scans each. An embedded picture's
/// original is read only by the viewer, so `embedded_pictures` keeps 512 MiB,
/// like `cover_originals`. A catalog cover is at most 500 pixels a side and
/// about 60 KB, so the 256 MiB of `catalog_covers` holds about 4,000 of them.
pub fn namespaces() -> Vec<Namespace> {
    vec![
        Namespace::new(
            RELEASE_FILES_NAMESPACE,
            Provenance::UserProvided,
            crate::CacheLimit::DEFAULT.bytes(),
        ),
        Namespace::new(COVER_BROWSE_NAMESPACE, Provenance::AppProvided, 1024 * 1024 * 1024),
        Namespace::new(COVER_LARGE_NAMESPACE, Provenance::AppProvided, 1024 * 1024 * 1024),
        Namespace::new(COVER_ORIGINALS_NAMESPACE, Provenance::AppProvided, 512 * 1024 * 1024),
        Namespace::new(RELEASE_PREVIEWS_NAMESPACE, Provenance::AppProvided, 1024 * 1024 * 1024),
        Namespace::new(EMBEDDED_PICTURES_NAMESPACE, Provenance::AppProvided, 512 * 1024 * 1024),
        Namespace::new(PERSON_IMAGES_NAMESPACE, Provenance::AppProvided, 256 * 1024 * 1024),
        Namespace::new(CATALOG_COVERS_NAMESPACE, Provenance::AppProvided, 256 * 1024 * 1024),
    ]
}

/// The library rows shared with the store. Local audio paths are deliberately
/// absent: a row references a file by its coven file id, and coven alone
/// knows where its bytes are.
pub fn synced_tables() -> Vec<SyncedTable> {
    vec![
        SyncedTable::new("people", RowIdentity::SharedKey),
        SyncedTable::new("person_merges", RowIdentity::SharedKey),
        SyncedTable::new("person_names", RowIdentity::SharedKey)
            .key_columns(["person_id", "name_key"]),
        SyncedTable::new("albums", RowIdentity::SharedKey),
        SyncedTable::new("album_people", RowIdentity::IndependentUuid),
        SyncedTable::new("releases", RowIdentity::IndependentUuid),
        SyncedTable::new("release_records", RowIdentity::SharedKey),
        SyncedTable::new("release_mediums", RowIdentity::IndependentUuid)
            .key_columns(["id", "release_id"]),
        SyncedTable::new("release_media", RowIdentity::IndependentUuid),
        SyncedTable::new("release_barcodes", RowIdentity::IndependentUuid),
        SyncedTable::new("release_discogs_details", RowIdentity::IndependentUuid),
        SyncedTable::new("labels", RowIdentity::SharedKey),
        SyncedTable::new("label_merges", RowIdentity::SharedKey),
        SyncedTable::new("release_labels", RowIdentity::IndependentUuid),
        SyncedTable::new("tracks", RowIdentity::IndependentUuid),
        SyncedTable::new("track_people", RowIdentity::IndependentUuid),
        SyncedTable::new("works", RowIdentity::SharedKey),
        SyncedTable::new("work_people", RowIdentity::SharedKey),
        SyncedTable::new("work_parts", RowIdentity::SharedKey),
        SyncedTable::new("track_works", RowIdentity::IndependentUuid),
        SyncedTable::new("release_person_roles", RowIdentity::IndependentUuid),
        SyncedTable::new("track_person_roles", RowIdentity::IndependentUuid),
        SyncedTable::new("release_files", RowIdentity::IndependentUuid)
            .file_column(FileColumn::new("file")),
        SyncedTable::new("audio_formats", RowIdentity::IndependentUuid),
        SyncedTable::new("audio_format_segments", RowIdentity::IndependentUuid),
        // A segment's points are one row, keyed by the segment's id.
        SyncedTable::new("audio_segment_scrub_points", RowIdentity::IndependentUuid)
            .key_columns(["audio_format_segment_id"]),
        // A carved track is one row, keyed by the track's id.
        SyncedTable::new("carved_tracks", RowIdentity::IndependentUuid).key_columns(["track_id"]),
        // The write naming a copy waits until its file is stored. An original
        // can pass a bound file's limit, so its reference trails the row.
        // A copy in a picture with transparency is a PNG, which is larger
        // than a JPEG, so the limits leave room for one.
        SyncedTable::new("covers", RowIdentity::SharedKey)
            .file_column(FileColumn::new("browse_file").bound_with_limit(COVER_BROWSE_LIMIT))
            .file_column(FileColumn::new("large_file").bound_with_limit(COVER_LARGE_LIMIT))
            .file_column(FileColumn::new("original_file")),
        SyncedTable::new("release_file_previews", RowIdentity::SharedKey)
            .file_column(FileColumn::new("file").bound()),
        // An original can pass a bound file's limit, so its reference trails
        // the row.
        SyncedTable::new("release_embedded_pictures", RowIdentity::IndependentUuid)
            .file_column(FileColumn::new("preview_file").bound())
            .file_column(FileColumn::new("original_file")),
        SyncedTable::new("release_embedded_picture_files", RowIdentity::IndependentUuid)
            .key_columns(["picture_id", "release_file_id"]),
        SyncedTable::new("person_images", RowIdentity::IndependentUuid)
            .file_column(FileColumn::new("file").bound()),
        SyncedTable::new("person_main_pictures", RowIdentity::SharedKey),
        SyncedTable::new("person_descriptions", RowIdentity::SharedKey),
        SyncedTable::new("person_texts", RowIdentity::SharedKey)
            .key_columns(["person_id", "language"]),
        SyncedTable::new("person_links", RowIdentity::IndependentUuid),
        SyncedTable::new("person_members", RowIdentity::SharedKey)
            .key_columns(["band_id", "member_id"]),
        SyncedTable::new("person_data_downloaded", RowIdentity::SharedKey),
        SyncedTable::new("artist_list_items", RowIdentity::SharedKey).key_columns([
            "list_key",
            "artist_key",
            "item_key",
        ]),
        SyncedTable::new("artist_list_sections", RowIdentity::SharedKey).key_columns([
            "list_key",
            "artist_key",
            "item_key",
            "section",
            "role",
            "role_words",
        ]),
        SyncedTable::new("artist_lists_saved", RowIdentity::SharedKey)
            .key_columns(["list_key", "artist_key"]),
        SyncedTable::new("lacked_albums", RowIdentity::SharedKey).key_columns(["item_key"]),
        SyncedTable::new("lacked_album_records", RowIdentity::SharedKey)
            .key_columns(["item_key", "catalog"]),
        SyncedTable::new("lacked_album_tracks", RowIdentity::SharedKey)
            .key_columns(["item_key", "track"]),
        SyncedTable::new("lacked_album_credits", RowIdentity::SharedKey)
            .key_columns(["item_key", "ordinal"]),
        SyncedTable::new("lacked_album_works", RowIdentity::SharedKey)
            .key_columns(["item_key", "track", "position"]),
        SyncedTable::new("lacked_album_work_people", RowIdentity::SharedKey)
            .key_columns(["item_key", "work_key", "position"]),
        SyncedTable::new("lacked_works", RowIdentity::SharedKey).key_columns(["work_key"]),
        SyncedTable::new("lacked_work_people", RowIdentity::SharedKey)
            .key_columns(["work_key", "position"]),
        SyncedTable::new("lacked_work_parts", RowIdentity::SharedKey)
            .key_columns(["work_key", "position"]),
        SyncedTable::new("catalog_covers", RowIdentity::SharedKey)
            .key_columns(["url"])
            .file_column(FileColumn::new("file").bound()),
    ]
}

#[cfg(test)]
#[path = "synced_tests.rs"]
mod tests;
