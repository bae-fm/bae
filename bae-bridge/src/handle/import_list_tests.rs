//! The import list's selection through the bridge object the macOS app holds.

use crate::types::{
    BridgeImportListFolds, BridgeImportListItem, BridgeImportListOrder, BridgeImportListRequest,
    BridgeImportListView, BridgeListRows, BridgePendingFilter, BridgeSelectionSummary,
    BridgeTriageTab,
};
use crate::BridgeListView;
use std::sync::Arc;

/// The candidate keys the view shows, top to bottom.
fn rows(value: &BridgeListView) -> Vec<Vec<u8>> {
    let BridgeListRows::Import { items, .. } = &value.rows else {
        panic!("the import list's window holds the import list's rows");
    };
    items
        .iter()
        .filter_map(|item| match item {
            BridgeImportListItem::Candidate { row, .. } => Some(row.candidate_key.clone()),
            _ => None,
        })
        .collect()
}

/// The view's values until one `accept` admits.
fn until(
    handle: &crate::handle::AppHandle,
    window: &Arc<crate::ListViewSubscription>,
    accept: impl Fn(&BridgeListView) -> bool,
) -> BridgeListView {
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
    handle: &crate::handle::AppHandle,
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

/// Combining the selected releases answers with the release it makes, and
/// keeping it as separate releases answers with the releases it returns:
/// the keys the app selects next.
#[test]
fn separating_the_selection_selects_the_releases_it_returns() {
    let handle = crate::handle::tests::fresh_bridge_handle();
    let fixture = bae_import::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let music = handle.root().join("music");
    for part in ["Part A", "Part B"] {
        let folder = music.join("Collection").join(part);
        handle.root().copy_fixture(&fixture, folder.join("01.flac"));
    }
    let music = handle.root().canonicalize(&music);
    let parts: Vec<Vec<u8>> = ["Part A", "Part B"]
        .iter()
        .map(|part| coven::path_bytes(&music.join("Collection").join(part)))
        .collect();
    handle.handle().runtime.block_on(async {
        // Nothing but the test acts on the candidates: a run going would hold
        // back combining them.
        handle.handle().settings().set_identify_automatically(false).await.unwrap();
        handle.handle().services.import_add_watched_folder(music.clone()).await.unwrap();
    });
    let list = handle.handle().import_list();
    let request = BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::PathAscending,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    };
    let window = list.subscribe_list_view(request.clone(), 0, 9).unwrap();
    let selection = list.subscribe_selection();
    until(handle.handle(), &window, |value| rows(value) == parts);

    selection.set_selected(parts.clone()).unwrap();
    until_selected(handle.handle(), &selection, |summary| summary.count == 2);
    let combined = handle
        .handle()
        .runtime
        .block_on(list.clone().combine_selection(request.clone(), parts.clone()))
        .unwrap();
    selection.set_selected(vec![combined.clone()]).unwrap();
    until_selected(handle.handle(), &selection, |summary| summary.count == 1);
    until(handle.handle(), &window, |value| rows(value) == vec![combined.clone()]);

    let returned = handle
        .handle()
        .runtime
        .block_on(list.clone().separate_selection(request.clone(), vec![combined.clone()]))
        .unwrap();
    assert_eq!(returned, parts);
    until(handle.handle(), &window, |value| rows(value) == parts);
    selection.set_selected(returned).unwrap();
    let separated = until_selected(handle.handle(), &selection, |summary| summary.count == 2);
    assert_eq!(separated.count, 2);
}

/// A bulk action writes its progress into the stream the app reads while it
/// runs, and the stream empties as it ends; once the app cancels that
/// stream, an action run after writes nothing into it.
#[test]
fn a_cancelled_progress_stream_hears_no_later_action() {
    let handle = crate::handle::tests::fresh_bridge_handle();
    let fixture = bae_import::test_fixtures::flac_dir().join("01 Test Track 1.flac");
    let music = handle.root().join("music");
    let folder = music.join("Album");
    handle.root().copy_fixture(&fixture, folder.join("01.flac"));
    let music = handle.root().canonicalize(&music);
    let key = coven::path_bytes(&music.join("Album"));
    handle.handle().runtime.block_on(async {
        handle.handle().settings().set_identify_automatically(false).await.unwrap();
        handle.handle().services.import_add_watched_folder(music.clone()).await.unwrap();
    });
    let list = handle.handle().import_list();
    let request = BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::PathAscending,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    };
    let window = list.subscribe_list_view(request.clone(), 0, 9).unwrap();
    let selection = list.subscribe_selection();
    until(handle.handle(), &window, |value| rows(value) == [key.clone()]);
    selection.set_selected(vec![key.clone()]).unwrap();
    until_selected(handle.handle(), &selection, |summary| summary.count == 1);

    let progress = list.selection_action_progress();
    handle
        .handle()
        .runtime
        .block_on(list.clone().run_selection_action(
            request.clone(),
            crate::types::BridgeCandidateAction::Skip,
            vec![key.clone()],
        ))
        .unwrap();
    let written = progress.written();
    assert!(
        matches!(
            written.as_slice(),
            [
                crate::screens::BridgeFastValueChange {
                    value: Some(crate::types::BridgeFastValue::SelectionActionProgress { .. }),
                    ..
                },
                ..,
                crate::screens::BridgeFastValueChange { value: None, .. },
            ]
        ),
        "the action's progress came and went: {written:?}"
    );
    assert_eq!(progress.latest(Vec::new()), None);

    progress.cancel();
    handle
        .handle()
        .runtime
        .block_on(list.clone().run_selection_action(
            request.clone(),
            crate::types::BridgeCandidateAction::Skip,
            vec![key.clone()],
        ))
        .unwrap();
    assert_eq!(
        handle.handle().runtime.block_on(progress.clone().next()),
        Err(bae_bridge_shared::BridgeError::Cancelled),
        "a cancelled stream hears no later action"
    );
    assert_eq!(progress.written(), written, "a cancelled stream takes no write");
}

/// A refusal of the import list's grouping calls crosses in the class core
/// gave it, as every import failure does, not as a plain import failure.
#[test]
fn a_grouping_refusal_crosses_in_the_class_core_gave_it() {
    let handle = crate::handle::tests::fresh_bridge_handle();
    let error = handle
        .handle()
        .runtime
        .block_on(handle.handle().clone().candidate_source_folders(b"no-such-candidate".to_vec()))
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
