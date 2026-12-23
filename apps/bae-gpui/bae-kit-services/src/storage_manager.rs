use std::{collections::BTreeSet, future::Future, ops::Range, pin::Pin, rc::Rc, sync::Arc};

use bae_bridge_transfers::{
    BridgeHeldStorageSelection, BridgeReleaseQueueRun, BridgeStorageRow, BridgeStorageSelection,
    BridgeTransfers, BridgeTransfersList, BridgeTransfersListCountExtra, BridgeTransfersListRows,
    BridgeUploadQueueRun,
};
use bae_gpui_bae_kit::{
    BridgeError, BridgeReleaseStorageAction, BridgeStorageFilter, BridgeStorageSort, BugReporter,
};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Pixels, Subscription};

use crate::{
    answer_command, BridgeListQueries, CancellableTaskSlot, CommandAnswer, LibraryListCount,
    ListAnchor, PaginatedList,
};

type StorageList = PaginatedList<BridgeStorageRow, String, BridgeTransfersListCountExtra>;
type StorageListQueries = BridgeListQueries<BridgeStorageRow, BridgeTransfersListCountExtra>;
type Ids = Pin<Box<dyn Future<Output = Result<Vec<String>, BridgeError>>>>;
type OpenQueue<T> = Box<dyn Fn() -> Arc<PulledValues<Option<T>>>>;
type SelectIds = Box<dyn Fn(Vec<String>) -> Result<(), BridgeError>>;
type ValidatedAction = Box<dyn FnOnce(Vec<String>)>;

#[derive(Clone, Debug)]
pub struct StorageListRequest {
    pub filter: BridgeStorageFilter,
    pub sort: BridgeStorageSort,
    pub search: String,
}

impl From<StorageListRequest> for BridgeTransfersList {
    fn from(request: StorageListRequest) -> Self {
        Self::Storage { sort: request.sort, filter: request.filter, search: request.search }
    }
}

pub struct StorageSelectionQuery {
    pub set_selected: SelectIds,
    pub values: Arc<PulledValues<BridgeStorageSelection>>,
}

pub struct StorageManagerReads {
    pub list: Box<dyn Fn(StorageListRequest) -> StorageListQueries>,
    pub selection: Box<dyn Fn(BridgeStorageFilter, String) -> StorageSelectionQuery>,
    pub ids_between: Box<dyn Fn(StorageListRequest, String, String) -> Ids>,
    pub ids: Box<dyn Fn(BridgeStorageFilter, String) -> Ids>,
    pub upload_queue: OpenQueue<BridgeUploadQueueRun>,
    pub download_queue: OpenQueue<BridgeReleaseQueueRun>,
    pub output_queue: OpenQueue<BridgeReleaseQueueRun>,
}

/// The rows of a window of the storage list. Rows of another list are a bug in the bridge: it goes
/// to `reporter`, and the read fails with it.
fn storage_rows(
    reporter: &dyn BugReporter,
    rows: BridgeTransfersListRows,
) -> Result<Vec<BridgeStorageRow>, BridgeError> {
    match rows {
        BridgeTransfersListRows::Storage { rows } => Ok(rows),
        _ => {
            let operation = "Read the storage list";
            let detail = "The storage list delivered rows of another list";
            tracing::error!(operation, detail, "The GPUI app reported a bug");
            reporter.report(operation, detail);
            Err(BridgeError::internal(detail))
        }
    }
}

impl StorageManagerReads {
    pub(crate) fn bridge(transfers: Arc<BridgeTransfers>, reporter: Arc<dyn BugReporter>) -> Self {
        let list = transfers.clone();
        let selection = transfers.clone();
        let between = transfers.clone();
        let ids = transfers.clone();
        let uploads = transfers.clone();
        let downloads = transfers.clone();
        Self {
            list: Box::new(move |request| {
                let reporter = reporter.clone();
                BridgeListQueries::transfers(list.clone(), request.into(), move |rows| {
                    storage_rows(reporter.as_ref(), rows)
                })
            }),
            selection: Box::new(move |filter, search| {
                let source = selection.subscribe_storage_selection(filter, search);
                let next = source.clone();
                let cancel = source.clone();
                StorageSelectionQuery {
                    set_selected: Box::new(move |ids| source.set_selected(ids)),
                    values: PulledValues::new(
                        move || next.clone().next(),
                        move || cancel.clone().cancel(),
                    ),
                }
            }),
            ids_between: Box::new(move |request, from, to| {
                Box::pin(between.clone().storage_ids_between(
                    request.sort,
                    request.filter,
                    request.search,
                    from,
                    to,
                ))
            }),
            ids: Box::new(move |filter, search| Box::pin(ids.clone().storage_ids(filter, search))),
            upload_queue: Box::new(move || {
                let source = uploads.subscribe_storage_upload_queue();
                let cancel = source.clone();
                PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
            }),
            download_queue: Box::new(move || {
                let source = downloads.subscribe_storage_download_queue();
                let cancel = source.clone();
                PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
            }),
            output_queue: Box::new(move || {
                let source = transfers.subscribe_storage_output_queue();
                let cancel = source.clone();
                PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
            }),
        }
    }
}

#[derive(Default)]
pub struct StorageQueues {
    pub uploads: Option<BridgeUploadQueueRun>,
    pub downloads: Option<BridgeReleaseQueueRun>,
    pub outputs: Option<BridgeReleaseQueueRun>,
}

/// The targets the person saw when a confirmation or folder prompt opened.
pub struct PendingStorageAction {
    selection: Rc<()>,
    action: BridgeReleaseStorageAction,
    targets: Vec<String>,
}

pub struct StorageManagerStore {
    reads: StorageManagerReads,
    unanswered: UnansweredCount,
    on_error: Rc<dyn Fn(BridgeError)>,
    request: Option<StorageListRequest>,
    list: Option<Entity<StorageList>>,
    queues: Option<Entity<StorageQueues>>,
    queue_reads: [ScreenSubscription; 3],
    selected: BTreeSet<String>,
    selection_identity: Rc<()>,
    answer: Option<BridgeStorageSelection>,
    selection_read: ScreenSubscription,
    selection_query: Option<StorageSelectionQuery>,
    range: CancellableTaskSlot,
    confirming: Option<(PendingStorageAction, ValidatedAction)>,
}

impl StorageManagerStore {
    pub fn new(
        reads: StorageManagerReads,
        unanswered: UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            reads,
            unanswered,
            on_error: Rc::new(on_error),
            request: None,
            list: None,
            queues: None,
            queue_reads: Default::default(),
            selected: BTreeSet::new(),
            selection_identity: Rc::new(()),
            answer: None,
            selection_read: ScreenSubscription::default(),
            selection_query: None,
            range: CancellableTaskSlot::default(),
            confirming: None,
        }
    }

    pub fn update(&mut self, request: StorageListRequest, cx: &mut Context<Self>) {
        self.invalidate_selection();
        self.open_queues(cx);
        let queries = (self.reads.list)(request.clone());
        if let Some(list) = &self.list {
            list.update(cx, |list, cx| list.replace(queries, cx));
        } else {
            let unanswered = self.unanswered.clone();
            let on_error = self.on_error.clone();
            self.list = Some(cx.new(|cx| {
                let mut list = StorageList::new(
                    queries,
                    unanswered,
                    |row| row.release.id.clone(),
                    move |error| on_error(error),
                );
                list.open(cx);
                list
            }));
        }
        self.request = Some(request.clone());
        self.open_selection(&request, cx);
        cx.notify();
    }

    pub fn observe_list<T: 'static>(
        &self,
        mut changed: impl FnMut(&mut T, &mut Context<T>) + 'static,
        cx: &mut Context<T>,
    ) -> Option<Subscription> {
        self.list.as_ref().map(|list| cx.observe(list, move |view, _, cx| changed(view, cx)))
    }

    pub fn row<'a>(&self, position: usize, cx: &'a App) -> Option<&'a BridgeStorageRow> {
        self.list.as_ref()?.read(cx).row(position)
    }

    pub fn count<'a>(
        &self,
        cx: &'a App,
    ) -> Option<&'a LibraryListCount<BridgeTransfersListCountExtra>> {
        self.list.as_ref()?.read(cx).count()
    }

    pub fn position_count(&self, cx: &App) -> usize {
        self.list.as_ref().map_or(0, |list| list.read(cx).position_count())
    }

    pub fn list_error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        let list = self.list.as_ref()?.read(cx);
        list.initial_error().or_else(|| list.read_error())
    }

    pub fn set_visible(
        &self,
        range: Range<usize>,
        anchor: Option<ListAnchor<String>>,
        cx: &mut App,
    ) {
        if let Some(list) = &self.list {
            list.update(cx, |list, _| list.set_visible(range, anchor));
        }
    }

    pub fn take_anchor_position(&self, cx: &mut App) -> Option<(usize, Pixels)> {
        self.list.as_ref()?.update(cx, |list, _| list.take_anchor_position())
    }

    pub fn queues(&self) -> Option<&Entity<StorageQueues>> {
        self.queues.as_ref()
    }

    pub fn selected(&self) -> &BTreeSet<String> {
        &self.selected
    }

    pub fn select(&mut self, selected: BTreeSet<String>, cx: &mut Context<Self>) {
        if selected != self.selected {
            self.invalidate_selection();
            self.selected = selected;
            self.send_selection();
            cx.notify();
        }
    }

    pub fn select_between(&mut self, from: String, to: String, cx: &Context<Self>) {
        if let Some(request) = self.request.clone() {
            self.select_ids((self.reads.ids_between)(request, from, to), cx);
        }
    }

    pub fn select_all(&mut self, cx: &Context<Self>) {
        if let Some(request) = &self.request {
            self.select_ids((self.reads.ids)(request.filter, request.search.clone()), cx);
        }
    }

    pub fn held_selection(&self) -> Option<&BridgeHeldStorageSelection> {
        self.answer.as_ref()?.held.as_ref()
    }

    pub fn sole_release(&self) -> Option<&str> {
        Some(self.held_selection()?.sole.as_ref()?.release_id.as_str())
    }

    pub fn begin_action(&self, action: BridgeReleaseStorageAction) -> Option<PendingStorageAction> {
        let held = self.held_selection()?;
        held.actions.contains(&action).then(|| PendingStorageAction {
            selection: self.selection_identity.clone(),
            action,
            targets: held.release_ids.clone(),
        })
    }

    /// Ask core again after returning from a prompt. Apply the action only
    /// to targets the person confirmed that still allow it.
    pub fn confirm_action(
        &mut self,
        pending: PendingStorageAction,
        on_valid: impl FnOnce(Vec<String>) + 'static,
        cx: &Context<Self>,
    ) {
        if !Rc::ptr_eq(&pending.selection, &self.selection_identity) {
            return;
        }
        let Some(request) = self.request.clone() else { return };
        self.confirming = Some((pending, Box::new(on_valid)));
        self.open_selection(&request, cx);
    }

    pub fn suspend(&mut self, cx: &mut Context<Self>) {
        self.invalidate_selection();
        self.request = None;
        self.selection_query = None;
        drop(self.selection_read.stop());
        for read in &mut self.queue_reads {
            drop(read.stop());
        }
        self.queues = None;
        if let Some(list) = &self.list {
            list.update(cx, |list, _| drop(list.suspend()));
        }
        cx.notify();
    }

    fn open_queues(&mut self, cx: &mut Context<Self>) {
        if self.queues.is_some() {
            return;
        }
        let queues = cx.new(|_| StorageQueues::default());
        queues.update(cx, |_, cx| {
            open_queue(
                &mut self.queue_reads[0],
                (self.reads.upload_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.uploads,
            );
            open_queue(
                &mut self.queue_reads[1],
                (self.reads.download_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.downloads,
            );
            open_queue(
                &mut self.queue_reads[2],
                (self.reads.output_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.outputs,
            );
        });
        self.queues = Some(queues);
    }

    fn invalidate_selection(&mut self) {
        self.range.cancel();
        self.confirming = None;
        self.answer = None;
        self.selection_identity = Rc::new(());
    }

    fn open_selection(&mut self, request: &StorageListRequest, cx: &Context<Self>) {
        drop(self.selection_read.stop());
        let query = (self.reads.selection)(request.filter, request.search.clone());
        let on_error = self.on_error.clone();
        self.selection_read.start_filtered(
            query.values.clone(),
            &self.unanswered,
            cx,
            Self::take_selection,
            move |error| on_error(error),
        );
        self.selection_query = Some(query);
        self.send_selection();
    }

    fn send_selection(&mut self) {
        if let Some(query) = &self.selection_query {
            match (query.set_selected)(self.selected.iter().cloned().collect()) {
                Ok(()) => self.selection_read.expect_answer(&self.unanswered),
                Err(error) => {
                    drop(self.selection_read.stop());
                    self.answer = None;
                    self.confirming = None;
                    (self.on_error)(error);
                }
            }
        }
    }

    fn take_selection(&mut self, answer: Result<BridgeStorageSelection, BridgeError>) -> Delivery {
        match answer {
            Ok(answer)
                if answer.asked.len() == self.selected.len()
                    && answer.asked.iter().all(|id| self.selected.contains(id)) =>
            {
                let changed = self.answer.as_ref() != Some(&answer);
                if let Some((pending, apply)) = self.confirming.take() {
                    if let Some(held) =
                        answer.held.as_ref().filter(|held| held.actions.contains(&pending.action))
                    {
                        let targets: Vec<_> = pending
                            .targets
                            .into_iter()
                            .filter(|id| held.release_ids.contains(id))
                            .collect();
                        if !targets.is_empty() {
                            apply(targets);
                        }
                    }
                }
                self.answer = Some(answer);
                return if changed { Delivery::Changed } else { Delivery::Unchanged };
            }
            Ok(_) => return Delivery::Stale,
            Err(error) => {
                self.confirming = None;
                self.answer = None;
                (self.on_error)(error);
            }
        }
        Delivery::Changed
    }

    fn select_ids(&mut self, command: Ids, cx: &Context<Self>) {
        self.range.replace(|| {
            answer_command(&self.unanswered, command, cx, |store, answer, cx| match answer {
                CommandAnswer::Returned(ids) => store.select(ids.into_iter().collect(), cx),
                CommandAnswer::Failed(error) => (store.on_error)(error),
            })
        });
    }
}

fn open_queue<V: PartialEq + 'static>(
    read: &mut ScreenSubscription,
    values: Arc<PulledValues<Option<V>>>,
    count: &UnansweredCount,
    on_error: &Rc<dyn Fn(BridgeError)>,
    cx: &Context<StorageQueues>,
    queue: impl Fn(&mut StorageQueues) -> &mut Option<V> + 'static,
) {
    let on_cancel = on_error.clone();
    let on_error = on_error.clone();
    read.start_filtered(
        values,
        count,
        cx,
        move |queues, answer| match answer {
            Ok(value) => {
                let current = queue(queues);
                if *current == value {
                    return Delivery::Unchanged;
                }
                *current = value;
                Delivery::Changed
            }
            Err(error) => {
                on_error(error);
                Delivery::Unchanged
            }
        },
        move |error| on_cancel(error),
    );
}

#[cfg(test)]
#[path = "storage_manager_tests.rs"]
mod tests;
