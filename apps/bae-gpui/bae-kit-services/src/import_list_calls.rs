use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCandidateAction, BridgeError, BridgeImportListCount,
    BridgeImportListExtension, BridgeImportListItem, BridgeImportListOrder,
    BridgeImportListRelease, BridgeImportListRequest, BridgeImportListReveal,
    BridgeImportListViewChange, BridgeImportQueueSummary, BridgePendingFilterEntry,
    BridgeSelectionActionFailure, BridgeSelectionActionProgress, BridgeSelectionSummary,
    ImportList,
};
use bae_gpui_bae_kit_store::{pulled, LatestFeed, LatestStream, PulledValues};
use gpui::App;

use crate::BridgeListQueries;

pub type ImportListQueries = BridgeListQueries<BridgeImportListItem, BridgeImportListCount>;
pub type ImportAnswer<T> = Pin<Box<dyn Future<Output = Result<T, BridgeError>>>>;
pub type ImportKeys = Vec<Vec<u8>>;
pub type ImportErrorReporter = Rc<dyn Fn(BridgeError, &mut App)>;
/// How far a bulk action over the selection has got, and the feed that keeps it there.
pub type ActionFeed =
    (LatestStream<BridgeSelectionActionProgress>, LatestFeed<BridgeSelectionActionProgress>);

pub struct ImportSelectionQuery {
    pub set_selected: Box<dyn Fn(ImportKeys) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeSelectionSummary>>,
}

/// The app's calls on the import list: the paginated list, the reads around it and the commands
/// over the same request.
pub trait ImportListCalls {
    fn queries(&self, request: BridgeImportListRequest) -> ImportListQueries;
    fn summary(&self) -> Arc<PulledValues<BridgeImportQueueSummary>>;
    fn filter_entries(&self) -> Arc<PulledValues<Vec<BridgePendingFilterEntry>>>;
    fn selection(&self) -> ImportSelectionQuery;
    fn view_change(
        &self,
        before: BridgeImportListRequest,
        after: BridgeImportListRequest,
        selected: ImportKeys,
        top: Option<Vec<u8>>,
    ) -> ImportAnswer<BridgeImportListViewChange>;
    fn reveal_candidate(
        &self,
        request: BridgeImportListRequest,
        key: Vec<u8>,
    ) -> ImportAnswer<Option<BridgeImportListReveal>>;
    fn release_beside(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListRelease>>;
    fn extend_beside(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
        anchor: Option<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListExtension>>;
    fn first_identifying_candidate(
        &self,
        order: BridgeImportListOrder,
    ) -> ImportAnswer<Option<Vec<u8>>>;
    fn keys(&self, request: BridgeImportListRequest) -> ImportAnswer<ImportKeys>;
    fn keys_between(
        &self,
        request: BridgeImportListRequest,
        from: Vec<u8>,
        to: Vec<u8>,
    ) -> ImportAnswer<ImportKeys>;
    fn selection_source_folders(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys>;
    fn combine_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<u8>>;
    fn separate_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys>;
    /// Follow how far a bulk action has got. `report` hears a failure of the stream, and `bugs` a
    /// value the stream should not have sent.
    fn selection_action_progress(
        &self,
        bugs: BugReports,
        report: ImportErrorReporter,
        cx: &App,
    ) -> ActionFeed;
    fn run_selection_action(
        &self,
        request: BridgeImportListRequest,
        action: BridgeCandidateAction,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<BridgeSelectionActionFailure>>;
}

/// The bridge's `call` on the import list, with `list` as its receiver.
macro_rules! command {
    ($list:ident.$call:ident($($arg:ident),+)) => {
        Box::pin(ImportList::$call($list.clone(), $($arg),+))
    };
}

impl ImportListCalls for Arc<ImportList> {
    fn queries(&self, request: BridgeImportListRequest) -> ImportListQueries {
        BridgeListQueries::importing(self.clone(), request)
    }

    fn summary(&self) -> Arc<PulledValues<BridgeImportQueueSummary>> {
        pulled!(self.subscribe_summary())
    }

    fn filter_entries(&self) -> Arc<PulledValues<Vec<BridgePendingFilterEntry>>> {
        pulled!(self.subscribe_filter_entries())
    }

    fn selection(&self) -> ImportSelectionQuery {
        let source = self.subscribe_selection();
        let control = source.clone();
        ImportSelectionQuery {
            set_selected: Box::new(move |keys| control.set_selected(keys)),
            values: pulled!(source),
        }
    }

    fn view_change(
        &self,
        before: BridgeImportListRequest,
        after: BridgeImportListRequest,
        selected: ImportKeys,
        top: Option<Vec<u8>>,
    ) -> ImportAnswer<BridgeImportListViewChange> {
        command!(self.view_change(before, after, selected, top))
    }

    fn reveal_candidate(
        &self,
        request: BridgeImportListRequest,
        key: Vec<u8>,
    ) -> ImportAnswer<Option<BridgeImportListReveal>> {
        command!(self.reveal_candidate(request, key))
    }

    fn release_beside(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListRelease>> {
        command!(self.release_beside(request, keys, top, upward))
    }

    fn extend_beside(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
        anchor: Option<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListExtension>> {
        command!(self.extend_beside(request, keys, anchor, top, upward))
    }

    fn first_identifying_candidate(
        &self,
        order: BridgeImportListOrder,
    ) -> ImportAnswer<Option<Vec<u8>>> {
        command!(self.first_identifying_candidate(order))
    }

    fn keys(&self, request: BridgeImportListRequest) -> ImportAnswer<ImportKeys> {
        command!(self.keys(request))
    }

    fn keys_between(
        &self,
        request: BridgeImportListRequest,
        from: Vec<u8>,
        to: Vec<u8>,
    ) -> ImportAnswer<ImportKeys> {
        command!(self.keys_between(request, from, to))
    }

    fn selection_source_folders(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys> {
        command!(self.selection_source_folders(request, keys))
    }

    fn combine_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<u8>> {
        command!(self.combine_selection(request, keys))
    }

    fn separate_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys> {
        command!(self.separate_selection(request, keys))
    }

    fn selection_action_progress(
        &self,
        bugs: BugReports,
        report: ImportErrorReporter,
        cx: &App,
    ) -> ActionFeed {
        LatestStream::bulk_action_progress(
            ImportList::selection_action_progress(self),
            bugs,
            move |error, cx| report(error, cx),
            cx,
        )
    }

    fn run_selection_action(
        &self,
        request: BridgeImportListRequest,
        action: BridgeCandidateAction,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<BridgeSelectionActionFailure>> {
        command!(self.run_selection_action(request, action, keys))
    }
}
