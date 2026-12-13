//! The order a playlist's picked tracks are read in.

use super::*;
use bae_app_base::test_libraries::{own_profile, storage_library};
use bae_members::profiles::Sharing;
use bae_util::test_ids::test_uuid;

#[tokio::test]
async fn picks_in_a_playlist_come_in_its_entry_order() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    own_profile(library.profiles()).await;
    let first = test_uuid("order-first");
    let second = test_uuid("order-second");
    let album = test_uuid("order-album");
    let release = test_uuid("order-release");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&album, "Order"),
        &release,
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    // The playlist's order is the reverse of the release's.
    let playlist = library
        .create_playlist("Evening", Sharing::Private, vec![second.clone(), first.clone()])
        .await
        .unwrap()
        .to_string();

    let store = library.store();
    let range =
        playlist_track_range(store, playlist.clone(), first.clone(), second.clone()).await.unwrap();
    assert_eq!(range, [second.clone(), first.clone()]);
    let picked = playlist_picked_tracks(
        store,
        playlist,
        vec![first.clone(), second.clone(), second.clone()],
    )
    .await
    .unwrap();
    assert_eq!(picked, range);
    library.manager().close().await.unwrap();
}
