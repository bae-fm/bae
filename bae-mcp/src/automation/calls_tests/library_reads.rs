//! What `release_detail_get`, `library_search` and `release_storage_action`
//! answer of a release the library holds.

use super::*;

fn one_track(folder: &bae_util::test_files::TestFolder, dir: &std::path::Path) {
    folder.write(
        dir.join("01 Track One.flac"),
        bae_import::test_fixtures::tagged_flac_bytes("Track One"),
    );
}

/// An automation over a library holding one imported release, and its id.
async fn held_release() -> (Automation, String, bae_library::OpenLibrary) {
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let (library, imported) = bae_library::test_libraries::imported_release_setup_with(
        &fakes,
        bae_catalogs::test_releases::discogs_test_release(
            "read-held",
            "Held Album",
            &[("Track One", "0:10")],
        ),
        "held",
        "read-held-import".to_string(),
        |dir| one_track(dir, dir.path()),
    )
    .await
    .expect("import the release");
    let open = bae_library::test_libraries::start_services(&library)
        .await
        .expect("the test library's services start");
    (Automation::new(open.clone()), imported.release_id, open)
}

/// A release's detail names its album, its tracks by side and its files.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_detail_names_its_tracks_and_files() {
    let (automation, release_id, _open) = held_release().await;

    let json = automation
        .call_tool(
            AutomationTool::ReleaseDetailGet,
            serde_json::json!({ "release_id": release_id }),
        )
        .await
        .expect("the release reads");

    assert_eq!(json["summary"]["id"], release_id);
    assert_eq!(json["tracks"].as_array().unwrap().len(), 1);
    assert_eq!(json["tracks"][0]["title"], "Track One");
    assert_eq!(json["track_groups"].as_array().unwrap().len(), 1);
    assert!(!json["files"].as_array().unwrap().is_empty());
    assert_eq!(json["summary"]["storage_state"]["place"], "on_one_device");
}

/// A release the library doesn't hold is not found.
#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_release_is_not_found() {
    let (automation, _release_id, _open) = held_release().await;

    let error = automation
        .call_tool(
            AutomationTool::ReleaseDetailGet,
            serde_json::json!({ "release_id": "no-such-release" }),
        )
        .await
        .expect_err("no such release");
    assert_eq!(error.kind(), "not_found");
    let error = automation
        .call_tool(
            AutomationTool::ReleaseStorageAction,
            serde_json::json!({
                "release_id": "no-such-release",
                "action": { "kind": "pin" },
            }),
        )
        .await
        .expect_err("no such release");
    assert_eq!(error.kind(), "not_found");
}

/// Library search finds the album and the track by their titles, and a blank
/// query finds nothing.
#[tokio::test(flavor = "multi_thread")]
async fn library_search_finds_albums_and_tracks() {
    let (automation, _release_id, _open) = held_release().await;

    let found = automation
        .call_tool(AutomationTool::LibrarySearch, serde_json::json!({ "query": "held" }))
        .await
        .expect("the search runs");
    assert_eq!(found["albums"][0]["title"], "Held Album");
    let found = automation
        .call_tool(AutomationTool::LibrarySearch, serde_json::json!({ "query": "track one" }))
        .await
        .expect("the search runs");
    assert_eq!(found["tracks"][0]["title"], "Track One");
    assert_eq!(found["tracks"][0]["album_title"], "Held Album");
    let blank = automation
        .call_tool(AutomationTool::LibrarySearch, serde_json::json!({ "query": "  " }))
        .await
        .expect("a blank query is no search");
    assert!(blank["albums"].as_array().unwrap().is_empty());
}
