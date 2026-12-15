//! Albums and releases a test seeds a test library with: rows written
//! straight to its store, and local releases whose files sit in a folder the
//! test made, imported as an import leaves them.

use super::TestLibrary;
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack, NewReleaseFile};
use bae_store::Store;
use bae_util::test_files::TestFolder;
use std::sync::Arc;
use time::UtcDateTime;

/// The id of the release [`seeded_release_library`] holds.
pub const SEEDED_RELEASE_ID: &str = "c61a9e19-f3ba-4728-842c-c59dbc82e238";

/// The id of the artist of [`seeded_release_library`]'s album.
pub fn seeded_artist_id() -> String {
    bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf")
}

/// A test library over one release, the release's track ids in order, and the
/// folder the library lives in, which must outlive it.
pub struct SeededReleaseLibrary {
    pub library: TestLibrary,
    pub track_ids: Vec<String>,
    pub folder: TestFolder,
}

/// A new library holding the album "Album Title" by "Test Artist", with one
/// release, [`SEEDED_RELEASE_ID`], of `track_count` tracks, none with an audio
/// file. No service is started on it.
pub async fn seeded_release_library(track_count: usize) -> SeededReleaseLibrary {
    let catalogs = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let folder = TestFolder::new();
    let db = Store::new_test(crate::SCHEMA, folder.path(), Arc::new(coven::SystemClock)).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let artist = DbPerson {
        id: seeded_artist_id(),
        name: "Test Artist".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    let release = DbRelease::new_test(&album.id, SEEDED_RELEASE_ID);
    records.insert_album(&album).await.unwrap();
    records
        .insert_album_person(&bae_records::DbAlbumPerson::new_test(&album.id, &artist.id))
        .await
        .unwrap();
    insert_release(&records, &release).await;
    let mut track_ids = Vec::with_capacity(track_count);
    for i in 0..track_count {
        let track_id = bae_util::test_ids::test_uuid(&format!("track-{i}"));
        let track = DbTrack::new_test(
            &release.id,
            &track_id,
            &format!("Track {i}"),
            u32::try_from(i + 1).expect("a test track number fits u32"),
        );
        records.insert_track(&track).await.unwrap();
        track_ids.push(track_id);
    }

    let library = TestLibrary::open(
        db,
        bae_app_dir::AppDir::under_home(folder.path()).unwrap(),
        catalogs.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    SeededReleaseLibrary { library, track_ids, folder }
}

/// An album with a fresh id, titled "Test Album".
pub fn test_album() -> DbAlbum {
    DbAlbum { year: Some(2024), ..DbAlbum::new_test("Test Album", &coven::UuidIds) }
}

/// The folder name of every [`test_release`]: where an export or a moved-to-this-device
/// copy of it is placed.
pub const TEST_RELEASE_FOLDER: &str = "Release Folder";

/// A release of `album_id` with a fresh id, imported from the folder
/// [`TEST_RELEASE_FOLDER`], and nothing else on it.
pub fn test_release(album_id: &str) -> DbRelease {
    DbRelease {
        source_folder_name: Some(TEST_RELEASE_FOLDER.to_string()),
        pressing: bae_types::pressing::Pressing {
            typed: bae_types::pressing::TypedPressing { year: Some(2024), ..Default::default() },
            ..bae_types::pressing::Pressing::blank()
        },
        ..DbRelease::new_test(album_id, &coven::IdSource::new_id(&coven::UuidIds).to_string())
    }
}

/// Write `release` and its one medium.
pub async fn insert_release(records: &bae_records::Records, release: &DbRelease) {
    records.insert_release(release).await.unwrap();
    records
        .insert_release_medium(&bae_records::DbReleaseMedium::new_test(&release.id))
        .await
        .unwrap();
}

/// A local release on an album titled `album_title`, its `files` written
/// under `dir` and recorded as this device's originals.
pub async fn insert_local_release_with_files(
    records: &bae_records::Records,
    folder: &bae_util::test_files::TestFolder,
    dir: impl AsRef<std::path::Path>,
    album_title: &str,
    files: &[(&str, &[u8])],
) -> DbRelease {
    let mut album = test_album();
    album.title = album_title.to_string();
    records.insert_album(&album).await.unwrap();
    insert_local_release_in_album(records, &album.id, folder, dir, files).await
}

/// Record a local release and its originals for an album the test already inserted.
pub(crate) async fn insert_local_release_in_album(
    records: &bae_records::Records,
    album_id: &str,
    folder: &bae_util::test_files::TestFolder,
    dir: impl AsRef<std::path::Path>,
    files: &[(&str, &[u8])],
) -> DbRelease {
    let release = test_release(album_id);
    insert_release(records, &release).await;
    let created_at = UtcDateTime::now();
    for (index, (name, bytes)) in files.iter().enumerate() {
        let path = folder.write(dir.as_ref().join(name), bytes);
        let file = NewReleaseFile::new(
            &release.id,
            name,
            bae_util::content_type::ContentType::Flac,
            bae_records::ReleaseFileRole::Other,
            bae_util::test_ids::test_uuid(&format!("{}-test-file-{index}", release.id)),
            created_at,
        );
        records.insert_file_for_test(&file, &path).await.unwrap();
    }
    release
}

/// Insert a local release and queue every file for upload.
/// The caller keeps uploads paused or leaves storage unconfigured.
pub async fn insert_release_with_queued_uploads(
    library: &TestLibrary,
    folder: &bae_util::test_files::TestFolder,
    dir: impl AsRef<std::path::Path>,
    album_title: &str,
    files: &[(&str, &[u8])],
) -> DbRelease {
    let release =
        insert_local_release_with_files(library.records(), folder, dir, album_title, files).await;
    library.transfers().upload_release(&release.id).await.unwrap();
    assert_eq!(
        library.records().queued_upload_count_for_release_for_test(&release.id).await.unwrap(),
        files.len(),
        "every file is queued"
    );
    release
}
