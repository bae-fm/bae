//! The open libraries the playback tests run over, and the playback object
//! over one.

use std::future::Future;
use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::{BridgeError, OperationRuntime};
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack};
use bae_store::Store;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

use crate::BridgePlayback;

/// An open library over a release of its own, with the release's track ids in
/// order and the folder it lives in. Its playback plays on a device with no
/// hardware behind it.
pub(crate) struct SeededLibrary {
    pub library: OpenLibrary,
    pub release_id: String,
    pub track_ids: Vec<String>,
    _folder: TestFolder,
}

/// An open library holding one release of `track_count` tracks, with nothing
/// playing. The tracks have no audio file.
pub(crate) async fn seeded_library(track_count: usize) -> SeededLibrary {
    let catalogs = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let folder = TestFolder::new();
    let db =
        Store::new_test(bae_app_base::SCHEMA, folder.path(), Arc::new(coven::SystemClock)).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let artist = DbPerson {
        id: bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf"),
        name: "Test Artist".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    let release = DbRelease::new_test(&album.id, "c61a9e19-f3ba-4728-842c-c59dbc82e238");
    records.insert_album(&album).await.unwrap();
    records
        .insert_album_person(&bae_records::DbAlbumPerson::new_test(&album.id, &artist.id))
        .await
        .unwrap();
    records.insert_release(&release).await.unwrap();
    records
        .insert_release_medium(&bae_records::DbReleaseMedium::new_test(&release.id))
        .await
        .unwrap();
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

    let library = bae_app_base::test_libraries::TestLibrary::open(
        db,
        bae_app_dir::AppDir::under_home(folder.path()).unwrap(),
        catalogs.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let library =
        bae_app_base::test_libraries::start_services(&library).await.expect("the services start");

    SeededLibrary { library, release_id: release.id, track_ids, _folder: folder }
}

/// The playback object over `library`, running on the test's runtime.
pub(crate) fn playback(library: &OpenLibrary) -> Arc<BridgePlayback> {
    let diagnostics = bae_diagnostics::Diagnostics::noop();
    BridgePlayback::new(
        library.clone(),
        OperationRuntime::new(tokio::runtime::Handle::current(), diagnostics.clone()),
        diagnostics,
    )
}

/// Pull `next` until `wanted` takes a value, failing the test if none ever
/// does.
pub(crate) async fn pull_until<T, F>(next: impl Fn() -> F, wanted: impl Fn(&T) -> bool) -> T
where
    F: Future<Output = Result<T, BridgeError>>,
{
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = next().await.expect("the pull reads");
            if wanted(&value) {
                return value;
            }
        }
    })
    .await
    .expect("the values get there")
}
