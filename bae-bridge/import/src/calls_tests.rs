//! The import list's selection through the bridge object the macOS app holds.

use crate::screens::{BridgeImportListWindow, ImportListViewSubscription};
use crate::types::{
    BridgeImportListFolds, BridgeImportListItem, BridgeImportListOrder, BridgeImportListRequest,
    BridgeImportListView, BridgePendingFilter, BridgeSelectionSummary, BridgeTriageTab,
};
use crate::BridgeImport;
use std::sync::Arc;

/// The import object over a fresh library in its own temporary directory, on
/// the runtime its calls run on. The fields drop in order: the object, then
/// the library's close on the runtime, then the runtime and the directory.
struct TestImport {
    import: Arc<BridgeImport>,
    library: bae_app_base::OpenLibrary,
    runtime: tokio::runtime::Runtime,
    root: bae_util::test_files::TestFolder,
}

impl TestImport {
    fn fresh() -> Self {
        let root = bae_util::test_files::TestFolder::new();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .thread_stack_size(16 * 1024 * 1024)
            .enable_all()
            .build()
            .expect("test runtime");
        let app_dir = bae_app_dir::AppDir::under_home(root.path()).unwrap();
        let sources = bae_app_base::test_libraries::TestSources::system();
        let (_installation, handle) =
            runtime.block_on(bae_store::test_fixtures::kept_store::blank_store_in(
                bae_app_base::SCHEMA,
                &app_dir.coven_app_dir(),
                &sources,
                |builder| builder,
            ));
        let library = runtime.block_on(async {
            let library = bae_app_base::test_libraries::test_library_from_handle(
                handle,
                root.path(),
                bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
                bae_util::http::Http::for_test(),
                &sources,
            )
            .await;
            bae_app_base::test_libraries::start_services(&library)
                .await
                .expect("the test library's services start")
        });
        let operations = bae_bridge_shared::OperationRuntime::new(
            runtime.handle().clone(),
            bae_diagnostics::Diagnostics::noop(),
        )
        .with_changes(library.store().undelivered_changes());
        let services =
            std::sync::Arc::new(crate::ImportServices::new(library.clone(), operations.clone()));
        let import = BridgeImport::new(services, library.clone(), operations);
        Self { import, library, runtime, root }
    }
}

impl Drop for TestImport {
    fn drop(&mut self) {
        self.runtime.block_on(self.library.close()).expect("the test library closes");
    }
}

/// The candidate keys the view shows, top to bottom.
fn rows(value: &BridgeImportListWindow) -> Vec<Vec<u8>> {
    value
        .rows
        .iter()
        .filter_map(|item| match item {
            BridgeImportListItem::Candidate { row, .. } => Some(row.candidate_key.clone()),
            _ => None,
        })
        .collect()
}

/// The view's values until one `accept` admits.
fn until(
    handle: &TestImport,
    window: &Arc<ImportListViewSubscription>,
    accept: impl Fn(&BridgeImportListWindow) -> bool,
) -> BridgeImportListWindow {
    handle.runtime.block_on(async {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let value = window.clone().next().await.expect("the view answers");
                if accept(&value) {
                    return value;
                }
            }
        })
        .await
        .expect("a view value meets the test's condition")
    })
}

/// The selection's values until one `accept` admits.
fn until_selected(
    handle: &TestImport,
    selection: &Arc<crate::ImportSelectionSubscription>,
    accept: impl Fn(&BridgeSelectionSummary) -> bool,
) -> BridgeSelectionSummary {
    handle.runtime.block_on(async {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let value = selection.clone().next().await.expect("the selection answers");
                if accept(&value) {
                    return value;
                }
            }
        })
        .await
        .expect("a selection value meets the test's condition")
    })
}

/// Run `save` while the test pulls the view and the selection as the app does,
/// which a save that changes them waits for. Each read has a pull loop of its
/// own: dropping a `next` can lose the value its task already took, so an
/// answer of one read must not drop the other's. Answers what `save` answered
/// and the last view value taken meanwhile.
fn saved<T>(
    handle: &TestImport,
    window: &Arc<ImportListViewSubscription>,
    selection: &Arc<crate::ImportSelectionSubscription>,
    save: impl std::future::Future<Output = T>,
) -> (T, Option<BridgeImportListWindow>) {
    let changes = handle.library.store().undelivered_changes();
    let ((answer, mut shown), _) =
        handle.runtime.block_on(changes.save_while_pulling(
            changes.save_while_pulling(save, || window.clone().next()),
            || selection.clone().next(),
        ));
    (answer, shown.pop())
}

/// Combining the selected releases answers with the release it makes, and
/// keeping it as separate releases answers with the releases it returns:
/// the keys the app selects next.
#[test]
fn separating_the_selection_selects_the_releases_it_returns() {
    let handle = TestImport::fresh();
    let fixture = bae_import::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let music = handle.root.join("music");
    for part in ["Part A", "Part B"] {
        let folder = music.join("Collection").join(part);
        handle.root.copy_fixture(&fixture, folder.join("01.flac"));
    }
    let music = handle.root.canonicalize(&music);
    let parts: Vec<Vec<u8>> = ["Part A", "Part B"]
        .iter()
        .map(|part| coven::path_bytes(&music.join("Collection").join(part)))
        .collect();
    handle.runtime.block_on(async {
        // Nothing but the test acts on the candidates: a run going would hold
        // back combining them.
        handle.library.preferences().set_identify_automatically(false).await.unwrap();
        handle.library.import().add_watched_folder(music.clone()).await.unwrap();
    });
    let list = handle.import.import_list();
    let request = BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::PathAscending,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    };
    let window = list
        .subscribe_list_view(
            request.clone(),
            bae_bridge_shared::lists::view::BridgeRowsOnScreen {
                first: 0,
                last: 9,
                keeps_top_row: false,
            },
        )
        .unwrap();
    let selection = list.subscribe_selection();
    until(&handle, &window, |value| rows(value) == parts);

    selection.set_selected(parts.clone()).unwrap();
    until_selected(&handle, &selection, |summary| summary.count == 2);
    let combine = list.clone().combine_selection(request.clone(), parts.clone());
    let (combined, shown) = saved(&handle, &window, &selection, combine);
    let combined = combined.unwrap();
    assert_eq!(rows(&shown.expect("the save waited for the view")), vec![combined.clone()]);
    selection.set_selected(vec![combined.clone()]).unwrap();
    until_selected(&handle, &selection, |summary| summary.count == 1);

    let separate = list.clone().separate_selection(request.clone(), vec![combined.clone()]);
    let (returned, shown) = saved(&handle, &window, &selection, separate);
    let returned = returned.unwrap();
    assert_eq!(returned, parts);
    assert_eq!(rows(&shown.expect("the save waited for the view")), parts);
    selection.set_selected(returned).unwrap();
    let separated = until_selected(&handle, &selection, |summary| summary.count == 2);
    assert_eq!(separated.count, 2);
}

/// A bulk action writes its progress into the stream the app reads while it
/// runs, and the stream empties as it ends; once the app cancels that
/// stream, an action run after writes nothing into it.
#[test]
fn a_cancelled_progress_stream_hears_no_later_action() {
    let handle = TestImport::fresh();
    let fixture = bae_import::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let music = handle.root.join("music");
    let folder = music.join("Album");
    handle.root.copy_fixture(&fixture, folder.join("01.flac"));
    let music = handle.root.canonicalize(&music);
    let key = coven::path_bytes(&music.join("Album"));
    handle.runtime.block_on(async {
        handle.library.preferences().set_identify_automatically(false).await.unwrap();
        handle.library.import().add_watched_folder(music.clone()).await.unwrap();
    });
    let list = handle.import.import_list();
    let request = BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::PathAscending,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    };
    let window = list
        .subscribe_list_view(
            request.clone(),
            bae_bridge_shared::lists::view::BridgeRowsOnScreen {
                first: 0,
                last: 9,
                keeps_top_row: false,
            },
        )
        .unwrap();
    let selection = list.subscribe_selection();
    until(&handle, &window, |value| rows(value) == [key.clone()]);
    selection.set_selected(vec![key.clone()]).unwrap();
    until_selected(&handle, &selection, |summary| summary.count == 1);

    let progress = list.selection_action_progress();
    let skip = || {
        list.clone().run_selection_action(
            request.clone(),
            crate::types::BridgeCandidateAction::Skip,
            vec![key.clone()],
        )
    };
    saved(&handle, &window, &selection, skip()).0.unwrap();
    let written = progress.written();
    assert!(
        matches!(
            written.as_slice(),
            [
                crate::screens::BridgeImportFastValueChange {
                    value: Some(
                        crate::types::BridgeImportFastValue::SelectionActionProgress { .. }
                    ),
                    ..
                },
                ..,
                crate::screens::BridgeImportFastValueChange { value: None, .. },
            ]
        ),
        "the action's progress came and went: {written:?}"
    );
    assert_eq!(progress.latest(Vec::new()), None);

    progress.cancel();
    saved(&handle, &window, &selection, skip()).0.unwrap();
    assert_eq!(
        handle.runtime.block_on(progress.clone().next()),
        Err(bae_bridge_shared::BridgeError::Cancelled),
        "a cancelled stream hears no later action"
    );
    assert_eq!(progress.written(), written, "a cancelled stream takes no write");
}

/// A refusal of the import list's grouping calls crosses in the class core
/// gave it, as every import failure does, not as a plain import failure.
#[test]
fn a_grouping_refusal_crosses_in_the_class_core_gave_it() {
    let handle = TestImport::fresh();
    let error = handle
        .runtime
        .block_on(handle.import.clone().candidate_source_folders(b"no-such-candidate".to_vec()))
        .unwrap_err();
    assert!(
        matches!(
            error,
            bae_bridge_shared::BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Internal,
                ..
            }
        ),
        "{error:?}"
    );
}

/// One candidate's runtime pulled end to end: a key with nothing stored reads
/// as idle, and cancelling ends the pulls.
#[test]
fn a_key_with_nothing_stored_reads_idle_and_cancelling_ends_the_pulls() {
    let handle = TestImport::fresh();
    let key = b"/watch/Album Title".to_vec();
    let watching = handle.import.subscribe_candidate_runtime(key.clone());
    let idle = handle.runtime.block_on(watching.clone().next()).expect("the pull reads");
    assert!(matches!(
        idle.identify_state,
        crate::types::BridgeShownIdentifyState::State {
            state: crate::types::BridgeIdentifyState::Idle
        }
    ));

    // Cancelling ends the pulls: a pull after it answers that it was
    // cancelled.
    handle.runtime.block_on(watching.clone().cancel()).unwrap();
    assert!(matches!(
        handle.runtime.block_on(watching.clone().next()),
        Err(bae_bridge_shared::BridgeError::Cancelled)
    ));
}
