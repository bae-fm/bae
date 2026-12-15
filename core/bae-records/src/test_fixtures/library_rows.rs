//! The records' rows other crates' tests check a library by: what the library
//! holds, and the reads two devices converge on, each handed out as a
//! [`ComparedRead`].

use bae_store::test_devices::ComparedRead;
use bae_store::Store;

// How many pins coven holds on the file `:file`.
coven::read!(
    PinsOfFile(file: String) { pins: i64 },
    "SELECT COUNT(*) AS pins FROM coven_pins AS pin WHERE pin.file = :file"
);

// Whether coven records the file `:file`.
coven::read!(
    CovenFileHeld(file: String) { held: bool },
    "SELECT EXISTS (SELECT 1 FROM coven_files AS stored WHERE stored.id = :file) AS held"
);

// How many work links and role credits the track `:track` holds.
coven::read!(
    TrackLinks(track: String) { works: i64, roles: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM track_works AS link WHERE link.track_id = :track) AS works,
           (SELECT COUNT(*) FROM track_person_roles AS role WHERE role.track_id = :track) AS roles
"#
);

// Each coven file this device knows.
coven::read!(EveryCovenFileId, "SELECT stored.id FROM coven_files AS stored");

// Every release's id.
coven::read!(EveryRelease, "SELECT release.id FROM releases AS release ORDER BY release.id");

// Every album's id.
coven::read!(EveryAlbum, "SELECT album.id FROM albums AS album ORDER BY album.id");

// Every track's id, with its release.
coven::read!(
    EveryTrack,
    "SELECT track.id, track.release_id FROM tracks AS track ORDER BY track.id"
);

// Every work's id.
coven::read!(EveryWork, "SELECT work.id FROM works AS work");

// Each work, by title, with its composers' names joined in credit order.
coven::read!(
    NamedWorks { composers: Option<String> },
    r#"
    SELECT work.title, work.composers
    FROM @crate::records::browse_fragments::WorkSummary AS work
    ORDER BY work.title, work.work_id
"#
);

// Each part of a work, by the two titles, in its work's order.
coven::read!(
    NamedWorkParts { work: String, part: String },
    r#"
    SELECT parent.title AS work, child.title AS part
    FROM work_parts AS membership
    JOIN works AS parent ON parent.id = membership.parent_work_id
    JOIN works AS child ON child.id = membership.child_work_id
    ORDER BY parent.title, membership.position
"#
);

// How many tracks the library holds.
coven::read!(TrackCount { tracks: u64 }, "SELECT COUNT(*) AS tracks FROM tracks AS track");

// A release of the album with the lowest id.
coven::read!(
    FirstAlbumRelease,
    r#"
    SELECT release.id
    FROM releases AS release
    WHERE release.album_id = (SELECT album.id FROM albums AS album ORDER BY album.id LIMIT 1)
    LIMIT 1
"#
);

// The album `album`'s releases and their places among its releases.
coven::read!(
    AlbumReleaseOrders(album: String),
    r#"
    SELECT release.id, release.album_order
    FROM releases AS release
    WHERE release.album_id = :album
"#
);

// Every release file with its release and the coven file it names.
coven::read!(
    EveryReleaseFile,
    "SELECT file.id, file.release_id, file.file FROM release_files AS file ORDER BY file.id"
);

// Each release file's coven file, and the hash and place coven records for
// it.
coven::read!(
    ReleaseFilesStored,
    r#"
    SELECT file.id, file.file, stored.hash, stored.coordinates
    FROM release_files AS file
    LEFT JOIN coven_files AS stored ON stored.id = file.file
"#
);

// Each release file that coven records, with its coven file and its place.
coven::read!(
    ReleaseFilesPlaced,
    r#"
    SELECT file.id, file.file, stored.coordinates
    FROM release_files AS file
    JOIN coven_files AS stored ON stored.id = file.file
"#
);

// The coven files of the release `release`: its files and its cover's copies
// and original.
coven::read!(
    CovenFilesOfRelease(release: String) { file: String },
    r#"
    SELECT file.file AS file FROM release_files AS file WHERE file.release_id = :release
    UNION ALL
    SELECT cover.browse_file AS file FROM covers AS cover WHERE cover.id = :release
    UNION ALL
    SELECT cover.large_file AS file FROM covers AS cover WHERE cover.id = :release
    UNION ALL
    SELECT cover.original_file AS file FROM covers AS cover
    WHERE cover.id = :release AND cover.original_file IS NOT NULL
"#
);

// Each release's cover's browse copy.
coven::read!(
    CoverBrowseFiles,
    "SELECT cover.id, cover.browse_file FROM covers AS cover ORDER BY cover.id"
);

// Each release's cover's browse copy, and the hash and place coven records
// for it.
coven::read!(
    CoverBrowseCopies,
    r#"
    SELECT cover.id, cover.browse_file, stored.hash, stored.coordinates
    FROM covers AS cover
    LEFT JOIN coven_files AS stored ON stored.id = cover.browse_file
"#
);

// Each release's media rows.
coven::read!(
    EveryReleaseMedia,
    r#"
    SELECT media.id, media.release_id, media.position, media.medium, media.count
    FROM release_media AS media
"#
);

// Each release's catalog records.
coven::read!(
    EveryCatalogRecord,
    "SELECT record.id, record.release_id, record.catalog FROM release_records AS record"
);

// Each artist merge, by absorbed artist: the absorbed artist and the artist
// it was merged into.
coven::read!(
    EveryPersonMerge,
    "SELECT merge.id, merge.into_person_id FROM person_merges AS merge ORDER BY merge.id"
);

// Each audio segment's scrub points.
coven::read!(
    EveryScrubPoints,
    r#"
    SELECT scrubbed.audio_format_segment_id, scrubbed.points
    FROM audio_segment_scrub_points AS scrubbed
"#
);

/// Every release `store` holds.
pub async fn release_ids(store: &Store) -> Vec<String> {
    let rows = store.read_rows(EveryReleaseParams {}).await.unwrap();
    rows.into_iter().map(|row| row.id).collect()
}

/// Every album `store` holds.
pub async fn album_ids(store: &Store) -> Vec<String> {
    let rows = store.read_rows(EveryAlbumParams {}).await.unwrap();
    rows.into_iter().map(|row| row.id).collect()
}

/// Every work `store` holds.
pub async fn work_ids(store: &Store) -> Vec<String> {
    let rows = store.read_rows(EveryWorkParams {}).await.unwrap();
    rows.into_iter().map(|row| row.id).collect()
}

/// Each work of `store`, by title, with its composers' names joined in credit
/// order.
pub async fn named_works(store: &Store) -> Vec<(String, Option<String>)> {
    let rows = store.read_rows(NamedWorksParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.title, row.composers)).collect()
}

/// Each part of a work of `store`, as the work's title and the part's, by the
/// work's title and then in the work's order.
pub async fn named_work_parts(store: &Store) -> Vec<(String, String)> {
    let rows = store.read_rows(NamedWorkPartsParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.work, row.part)).collect()
}

/// How many tracks `store` holds.
pub async fn track_count(store: &Store) -> u64 {
    store.read_row(TrackCountParams {}).await.unwrap().tracks
}

/// A release of the album with the lowest id in `store`.
pub async fn first_album_release(store: &Store) -> String {
    store.read_row(FirstAlbumReleaseParams {}).await.unwrap().id
}

/// The coven files of the releases `releases` in `store`: their files and
/// their covers' copies and originals.
pub async fn coven_files_of_releases(store: &Store, releases: &[&str]) -> Vec<String> {
    let mut files = Vec::new();
    for release in releases {
        let rows = store
            .read_rows(CovenFilesOfReleaseParams { release: release.to_string() })
            .await
            .unwrap();
        files.extend(rows.into_iter().map(|row| row.file));
    }
    files
}

/// The rows a deletion of releases or albums removes from the records: the
/// releases, albums and tracks, the release files and the covers, each as its
/// ids and the ids it names.
#[derive(Debug, PartialEq)]
pub struct DeletableRows {
    pub releases: Vec<String>,
    pub albums: Vec<String>,
    /// Each track and its release.
    pub tracks: Vec<(String, String)>,
    /// Each release file, its release and its coven file.
    pub release_files: Vec<(String, String, String)>,
    /// Each cover and its browse copy's coven file.
    pub covers: Vec<(String, String)>,
}

/// The rows a deletion of releases or albums would remove from `store`.
pub async fn deletable_rows(store: &Store) -> DeletableRows {
    let tracks = store.read_rows(EveryTrackParams {}).await.unwrap();
    let release_files = store.read_rows(EveryReleaseFileParams {}).await.unwrap();
    let covers = store.read_rows(CoverBrowseFilesParams {}).await.unwrap();
    DeletableRows {
        releases: release_ids(store).await,
        albums: album_ids(store).await,
        tracks: tracks.into_iter().map(|row| (row.id, row.release_id)).collect(),
        release_files: release_files
            .into_iter()
            .map(|row| (row.id, row.release_id, row.file))
            .collect(),
        covers: covers.into_iter().map(|row| (row.id, row.browse_file)).collect(),
    }
}

/// How many pins coven holds on the file `file` in `store`.
pub async fn pins_of_file(store: &Store, file: &str) -> i64 {
    store.read_row(PinsOfFileParams { file: file.to_string() }).await.unwrap().pins
}

/// Whether coven records the file `file` in `store`.
pub async fn coven_file_held(store: &Store, file: &str) -> bool {
    store.read_row(CovenFileHeldParams { file: file.to_string() }).await.unwrap().held
}

/// How many work links and role credits the track `track` holds in `store`.
pub async fn track_links(store: &Store, track: &str) -> (i64, i64) {
    let row = store.read_row(TrackLinksParams { track: track.to_string() }).await.unwrap();
    (row.works, row.roles)
}

/// Every release's id.
pub fn every_release() -> ComparedRead<EveryReleaseParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryReleaseParams {}, |row| row.id)
}

/// Every album's id.
pub fn every_album() -> ComparedRead<EveryAlbumParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryAlbumParams {}, |row| row.id)
}

/// The album `album`'s releases and their places among its releases.
pub fn album_release_orders(
    album: &str,
) -> ComparedRead<AlbumReleaseOrdersParams, impl std::fmt::Debug> {
    ComparedRead::new(AlbumReleaseOrdersParams { album: album.to_string() }, |row| {
        (row.id, row.album_order)
    })
}

/// Every coven file's id.
pub fn every_coven_file_id() -> ComparedRead<EveryCovenFileIdParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryCovenFileIdParams {}, |row| row.id)
}

/// Every release file with its release and the coven file it names.
pub fn every_release_file() -> ComparedRead<EveryReleaseFileParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryReleaseFileParams {}, |row| (row.id, row.release_id, row.file))
}

/// Each release file's coven file, and the hash and place coven records for
/// it.
pub fn release_files_stored() -> ComparedRead<ReleaseFilesStoredParams, impl std::fmt::Debug> {
    ComparedRead::new(ReleaseFilesStoredParams {}, |row| {
        (row.id, row.file, row.hash, row.coordinates)
    })
}

/// Each release file that coven records, with its coven file and its place.
pub fn release_files_placed() -> ComparedRead<ReleaseFilesPlacedParams, impl std::fmt::Debug> {
    ComparedRead::new(ReleaseFilesPlacedParams {}, |row| (row.id, row.file, row.coordinates))
}

/// Each release's cover's browse copy.
pub fn cover_browse_files() -> ComparedRead<CoverBrowseFilesParams, impl std::fmt::Debug> {
    ComparedRead::new(CoverBrowseFilesParams {}, |row| (row.id, row.browse_file))
}

/// Each release's cover's browse copy, and the hash and place coven records
/// for it.
pub fn cover_browse_copies() -> ComparedRead<CoverBrowseCopiesParams, impl std::fmt::Debug> {
    ComparedRead::new(CoverBrowseCopiesParams {}, |row| {
        (row.id, row.browse_file, row.hash, row.coordinates)
    })
}

/// Each release's media rows.
pub fn every_release_media() -> ComparedRead<EveryReleaseMediaParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryReleaseMediaParams {}, |row| {
        (row.id, row.release_id, row.position, row.medium, row.count)
    })
}

/// Each release's catalog records.
pub fn every_catalog_record() -> ComparedRead<EveryCatalogRecordParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryCatalogRecordParams {}, |row| (row.id, row.release_id, row.catalog))
}

/// Each artist merge.
pub fn every_person_merge() -> ComparedRead<EveryPersonMergeParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryPersonMergeParams {}, |row| (row.id, row.into_person_id))
}

/// Each audio segment's scrub points.
pub fn every_scrub_points() -> ComparedRead<EveryScrubPointsParams, impl std::fmt::Debug> {
    ComparedRead::new(EveryScrubPointsParams {}, |row| (row.audio_format_segment_id, row.points))
}
