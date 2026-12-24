use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeError, BridgeImportListCount, BridgeImportListExtension,
    BridgeImportListItem, BridgeImportListOrder, BridgeImportListRelease, BridgeImportListRequest,
    BridgeImportListReveal, BridgeImportListViewChange, BridgeImportQueueSummary,
    BridgePendingFilterEntry, BridgeSelectionActionFailure, BridgeSelectionActionProgress,
    BridgeSelectionSummary, BugReporter, ImportList,
};
use bae_gpui_bae_kit_store::{pulled, LatestFeed, LatestStream, PulledValues};
use gpui::App;

use crate::BridgeListQueries;

pub type ImportListQueries = BridgeListQueries<BridgeImportListItem, BridgeImportListCount>;
pub type ImportAnswer<T> = Pin<Box<dyn Future<Output = Result<T, BridgeError>>>>;
pub type ImportKeys = Vec<Vec<u8>>;
pub type ImportErrorReporter = Rc<dyn Fn(BridgeError, &mut App)>;
type Open<V> = Box<dyn Fn() -> Arc<PulledValues<V>>>;
type SelectedOp<V> = Box<dyn Fn(BridgeImportListRequest, ImportKeys) -> ImportAnswer<V>>;
type ActionFeed =
    (LatestStream<BridgeSelectionActionProgress>, LatestFeed<BridgeSelectionActionProgress>);
type Reveal =
    Box<dyn Fn(BridgeImportListRequest, Vec<u8>) -> ImportAnswer<Option<BridgeImportListReveal>>>;
type Position = Box<dyn Fn(BridgeImportListRequest, Vec<u8>) -> ImportAnswer<Option<u64>>>;
type ReleaseBeside = Box<
    dyn Fn(
        BridgeImportListRequest,
        ImportKeys,
        u64,
        bool,
    ) -> ImportAnswer<Option<BridgeImportListRelease>>,
>;
type ExtendBeside = Box<
    dyn Fn(
        BridgeImportListRequest,
        ImportKeys,
        Option<Vec<u8>>,
        u64,
        bool,
    ) -> ImportAnswer<Option<BridgeImportListExtension>>,
>;
type KeysBetween =
    Box<dyn Fn(BridgeImportListRequest, Vec<u8>, Vec<u8>) -> ImportAnswer<ImportKeys>>;
type FollowAction = Box<dyn Fn(ImportErrorReporter, &App) -> ActionFeed>;

pub struct ImportSelectionQuery {
    pub set_selected: Box<dyn Fn(ImportKeys) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeSelectionSummary>>,
}

/// The paginated list, the reads around it and the commands over the same request.
pub struct ImportListHandle {
    pub queries: Box<dyn Fn(BridgeImportListRequest) -> ImportListQueries>,
    pub summary: Open<BridgeImportQueueSummary>,
    pub filter_entries: Open<Vec<BridgePendingFilterEntry>>,
    pub selection: Box<dyn Fn() -> ImportSelectionQuery>,
    pub view_change: Box<
        dyn Fn(
            BridgeImportListRequest,
            BridgeImportListRequest,
            ImportKeys,
        ) -> ImportAnswer<BridgeImportListViewChange>,
    >,
    pub reveal_candidate: Reveal,
    pub candidate_position: Position,
    pub release_beside: ReleaseBeside,
    pub extend_beside: ExtendBeside,
    pub first_identifying_candidate:
        Box<dyn Fn(BridgeImportListOrder) -> ImportAnswer<Option<Vec<u8>>>>,
    pub keys: Box<dyn Fn(BridgeImportListRequest) -> ImportAnswer<ImportKeys>>,
    pub keys_between: KeysBetween,
    pub selection_source_folders: SelectedOp<ImportKeys>,
    pub combine_selection: SelectedOp<Vec<u8>>,
    pub separate_selection: SelectedOp<ImportKeys>,
    pub selection_action_progress: FollowAction,
    pub run_selection_action: Box<
        dyn Fn(
            BridgeImportListRequest,
            BridgeCandidateAction,
            ImportKeys,
        ) -> ImportAnswer<Vec<BridgeSelectionActionFailure>>,
    >,
}

macro_rules! command {
    ($list:ident, $call:ident($($arg:ident),+)) => {{
        let list = $list.clone();
        Box::new(move |$($arg),+| Box::pin(list.clone().$call($($arg),+)))
    }};
}

impl ImportListHandle {
    pub fn bridge(list: Arc<ImportList>, reporter: Arc<dyn BugReporter>) -> Self {
        let queries = list.clone();
        let summary = list.clone();
        let filters = list.clone();
        let selection = list.clone();
        let progress = list.clone();
        Self {
            queries: Box::new(move |request| {
                BridgeListQueries::importing(queries.clone(), request)
            }),
            summary: Box::new(move || pulled!(summary.subscribe_summary())),
            filter_entries: Box::new(move || pulled!(filters.subscribe_filter_entries())),
            selection: Box::new(move || {
                let source = selection.subscribe_selection();
                let control = source.clone();
                ImportSelectionQuery {
                    set_selected: Box::new(move |keys| control.set_selected(keys)),
                    values: pulled!(source),
                }
            }),
            view_change: command!(list, view_change(before, after, selected)),
            reveal_candidate: command!(list, reveal_candidate(request, key)),
            candidate_position: command!(list, candidate_position(request, key)),
            release_beside: command!(list, release_beside(request, keys, top, upward)),
            extend_beside: command!(list, extend_beside(request, keys, anchor, top, upward)),
            first_identifying_candidate: command!(list, first_identifying_candidate(order)),
            keys: command!(list, keys(request)),
            keys_between: command!(list, keys_between(request, from, to)),
            selection_source_folders: command!(list, selection_source_folders(request, keys)),
            combine_selection: command!(list, combine_selection(request, keys)),
            separate_selection: command!(list, separate_selection(request, keys)),
            selection_action_progress: Box::new(move |report, cx| {
                LatestStream::bulk_action_progress(
                    progress.selection_action_progress(),
                    reporter.clone(),
                    move |error, cx| report(error, cx),
                    cx,
                )
            }),
            run_selection_action: command!(list, run_selection_action(request, action, keys)),
        }
    }
}
