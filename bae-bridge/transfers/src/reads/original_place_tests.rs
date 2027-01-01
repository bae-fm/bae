//! What *Reveal in Finder* opens for an original.

use super::original_place;
use bae_app_base::test_libraries::{insert_local_release_with_files, storage_library};
use bae_util::test_files::TestFolder;

/// The original while it is there, its folder once it is gone, and the folder
/// above that one once the folder is gone too. No place for a file that the
/// release does not have.
#[tokio::test]
async fn the_original_or_the_nearest_folder_that_is_there() {
    let folder = TestFolder::new();
    let (library, _storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let release = insert_local_release_with_files(
        library.records(),
        &folder,
        "music/album",
        "Album Title",
        &[("a.flac", b"audio")],
    )
    .await;
    let place = async |name: &str| {
        original_place(library.store(), release.id.clone(), name.to_string()).await.unwrap()
    };
    let shown = |name: &str| Some(folder.path().join(name));

    assert_eq!(place("a.flac").await, shown("music/album/a.flac"));
    assert_eq!(place("b.flac").await, None);

    folder.remove("music/album/a.flac");
    assert_eq!(place("a.flac").await, shown("music/album"));

    std::fs::remove_dir(folder.path().join("music/album")).unwrap();
    assert_eq!(place("a.flac").await, shown("music"));
}
