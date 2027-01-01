//! What `release_detail_get`, `library_search` and `release_storage_action`
//! answer of a release the library holds.

use super::*;

fn one_track(folder: &bae_util::test_files::TestFolder, dir: &std::path::Path) {
    folder.write(
        dir.join("01 Track One.flac"),
        bae_import::test_fixtures::tagged_flac_bytes("Track One"),
    );
}

/// A release's detail, and the search over its titles, name its album, its
/// tracks by side and its files. One import serves both, since an import is
/// what costs.
#[tokio::test(flavor = "multi_thread")]
async fn a_held_release_is_read_by_detail_and_found_by_search() {
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let (library, imported) = bae_app_base::test_libraries::imported_release_setup_with(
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
    let open = bae_app_base::test_libraries::start_services(&library)
        .await
        .expect("the test library's services start");
    let automation = tools_over(&open);

    let json = automation
        .call_tool(
            AutomationTool::ReleaseDetailGet,
            serde_json::json!({ "release_id": imported.release_id }),
        )
        .await
        .expect("the release reads");
    assert_eq!(json["summary"]["id"], imported.release_id);
    assert_eq!(json["tracks"].as_array().unwrap().len(), 1);
    assert_eq!(json["tracks"][0]["title"], "Track One");
    assert_eq!(json["track_groups"].as_array().unwrap().len(), 1);
    assert!(!json["files"].as_array().unwrap().is_empty());
    assert_eq!(json["summary"]["storage_state"]["place"], "on_one_device");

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
}

/// A blank search finds nothing, and a release the library doesn't hold is
/// not found, by detail and by storage action.
#[tokio::test(flavor = "multi_thread")]
async fn a_blank_search_finds_nothing_and_an_unknown_release_is_not_found() {
    let fixture = automation_over().await;

    let blank = fixture
        .automation
        .call_tool(AutomationTool::LibrarySearch, serde_json::json!({ "query": "  " }))
        .await
        .expect("a blank query is no search");
    assert!(blank["albums"].as_array().unwrap().is_empty());
    let error = fixture
        .automation
        .call_tool(
            AutomationTool::ReleaseDetailGet,
            serde_json::json!({ "release_id": "no-such-release" }),
        )
        .await
        .expect_err("no such release");
    assert_eq!(error.kind(), "not_found");
    let error = fixture
        .automation
        .call_tool(
            AutomationTool::ReleaseStorageAction,
            serde_json::json!({ "release_id": "no-such-release", "action": { "kind": "pin" } }),
        )
        .await
        .expect_err("no such release");
    assert_eq!(error.kind(), "not_found");
}

/// A release whose move to the cloud failed offers no storage action. Its
/// detail names the changed file, an upload is refused with why, and cancel
/// ends the move.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_in_a_failed_move_says_why_it_offers_no_upload() {
    let folder = bae_util::test_files::TestFolder::new();
    let (library, storage) = bae_app_base::test_libraries::storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    bae_app_base::test_libraries::connect_storage(library.manager(), library.store(), &storage)
        .await;
    let release = bae_app_base::test_libraries::insert_release_with_queued_uploads(
        &library,
        &folder,
        "moving",
        "Album Title",
        &[("a.flac", b"imported")],
    )
    .await;
    folder.write("moving/a.flac", b"changed since");
    library.transfers().drain_uploads_expecting_work().await.unwrap();
    let open = bae_app_base::test_libraries::start_services(&library)
        .await
        .expect("the test library's services start");
    let automation = tools_over(&open);
    let detail = || async {
        automation
            .call_tool(
                AutomationTool::ReleaseDetailGet,
                serde_json::json!({ "release_id": release.id }),
            )
            .await
            .expect("the release reads")
    };
    let act = |kind: &'static str| {
        automation.call_tool(
            AutomationTool::ReleaseStorageAction,
            serde_json::json!({ "release_id": release.id, "action": { "kind": kind } }),
        )
    };

    let failed = detail().await;
    assert_eq!(failed["summary"]["move_failure"]["changed"], "a.flac");
    assert_eq!(failed["summary"]["storage_actions"], serde_json::json!([]));
    let refusal = act("upload").await.expect_err("the failed move offers no upload");
    assert!(
        refusal.message().contains("move to the cloud failed"),
        "unexpected refusal: {}",
        refusal.message()
    );

    act("cancel").await.expect("cancel ends the failed move");
    let cancelled = detail().await;
    assert_eq!(cancelled["summary"]["move_failure"], serde_json::Value::Null);
    assert_eq!(cancelled["summary"]["storage_actions"], serde_json::json!(["upload"]));
}

/// On the computer that keeps the library a release is on that computer, with
/// what is wrong with an original of it, and offers no action. An upload is
/// refused with core's own words for it.
#[test]
fn a_release_on_the_keeping_computer_has_one_state_and_no_action() {
    use bae_app_base::test_libraries::kept_computer::KeepingComputer;
    bae_app_base::test_libraries::on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let folder = bae_util::test_files::TestFolder::new();
        let release = bae_app_base::test_libraries::insert_local_release_with_files(
            computer.device.library.records(),
            &folder,
            "kept",
            "Album Title",
            &[("a.flac", b"imported")],
        )
        .await;
        let closed = computer.closed().await;
        folder.write("kept/a.flac", b"changed since");
        let computer = closed.opened().await;
        let open = bae_app_base::test_libraries::start_services(&computer.device.library)
            .await
            .expect("the test library's services start");
        let automation = tools_over(&open);
        // coven checks the originals in the background as the library opens.
        let params = crate::reads::release::ReleaseOfParams { release: release.id.clone() };
        let mut unread = computer.device.library.store().subscribe(params).process(|rows| {
            let storage = &rows.first().expect("the release").storage;
            Ok::<_, bae_store::DbError>(matches!(
                storage.state()?,
                bae_records::ReleaseStorageState::OnThisComputer { unavailable: Some(_) }
            ))
        });
        bae_app_base::followed::query_matching(&mut unread, |unread| *unread).await;

        let detail = automation
            .call_tool(
                AutomationTool::ReleaseDetailGet,
                serde_json::json!({ "release_id": release.id }),
            )
            .await
            .expect("the release reads");
        assert_eq!(
            detail["summary"]["storage_state"],
            serde_json::json!({
                "place": "on_this_computer",
                "unavailable": { "problem": "changed", "file_name": "a.flac", "files": 1 },
            })
        );
        assert_eq!(detail["summary"]["storage_actions"], serde_json::json!([]));
        let refusal = automation
            .call_tool(
                AutomationTool::ReleaseStorageAction,
                serde_json::json!({ "release_id": release.id, "action": { "kind": "upload" } }),
            )
            .await
            .expect_err("the keeping computer uploads nothing");
        assert_eq!(refusal.kind(), "validation");
        assert!(
            refusal.message().contains("a computer keeps this library"),
            "unexpected refusal: {}",
            refusal.message()
        );
        computer.close().await;
    });
}
