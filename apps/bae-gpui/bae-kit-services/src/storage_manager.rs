use std::{collections::BTreeSet, future::Future, ops::Range, pin::Pin, rc::Rc, sync::Arc};

use bae_bridge_transfers::{
    BridgeHeldStorageSelection, BridgeReleaseQueueRun, BridgeStorageListExtension,
    BridgeStorageListRelease, BridgeStorageRow, BridgeStorageSelection, BridgeTransfers,
    BridgeTransfersList, BridgeTransfersListCountExtra, BridgeUploadQueueRun,
};
use bae_gpui_bae_kit::{
    BridgeError, BridgeReleaseStorageAction, BridgeStorageFilter, BridgeStorageSort, BugReporter,
};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Pixels, Subscription, Task};

use crate::{
    answer_command, answer_while_current, counted_find, list_answers, BridgeListQueries,
    CommandAnswer, LibraryListCount, ListAnchor, ListReadFailed, PaginatedList,
};

type StorageList = PaginatedList<BridgeStorageRow, String, BridgeTransfersListCountExtra>;
type StorageListQueries = BridgeListQueries<BridgeStorageRow, BridgeTransfersListCountExtra>;
type Answer<T> = Pin<Box<dyn Future<Output = Result<T, BridgeError>>>>;
type Ids = Answer<Vec<String>>;
type Beside = Answer<Option<BridgeStorageListRelease>>;
type Extension = Answer<Option<BridgeStorageListExtension>>;
type ExtendBeside =
    Box<dyn Fn(StorageListRequest, Vec<String>, Option<String>, u64, bool) -> Extension>;
type Position = Answer<Option<u64>>;
type OpenQueue<T> = Box<dyn Fn() -> Arc<PulledValues<Option<T>>>>;
type SelectIds = Box<dyn Fn(Vec<String>) -> Result<(), BridgeError>>;
type ValidatedAction = Box<dyn FnOnce(Vec<String>)>;

#[derive(Clone, Debug)]
pub struct StorageListRequest {
    pub filter: BridgeStorageFilter,
    pub sort: BridgeStorageSort,
    pub search: String,
}

impl StorageListRequest {
    /// Whether this request lists the releases `other` lists, in whatever order.
    fn same_releases(&self, other: &Self) -> bool {
        self.filter == other.filter && self.search == other.search
    }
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
    /// The release an arrow key picks: the request, the releases to move from, the position of
    /// the first row on screen and whether the key goes up.
    pub release_beside: Box<dyn Fn(StorageListRequest, Vec<String>, u64, bool) -> Beside>,
    /// What a Shift press of an arrow key selects: `release_beside`'s release, and the releases
    /// from the anchor, the third argument, to it.
    pub extend_beside: ExtendBeside,
    /// Where the list under the request shows a release.
    pub release_position: Box<dyn Fn(StorageListRequest, String) -> Position>,
    pub ids: Box<dyn Fn(BridgeStorageFilter, String) -> Ids>,
    pub upload_queue: OpenQueue<BridgeUploadQueueRun>,
    pub download_queue: OpenQueue<BridgeReleaseQueueRun>,
    pub output_queue: OpenQueue<BridgeReleaseQueueRun>,
}

impl StorageManagerReads {
    pub fn bridge(transfers: Arc<BridgeTransfers>, reporter: Arc<dyn BugReporter>) -> Self {
        let list = transfers.clone();
        let selection = transfers.clone();
        let between = transfers.clone();
        let beside = transfers.clone();
        let extension = transfers.clone();
        let position = transfers.clone();
        let ids = transfers.clone();
        let uploads = transfers.clone();
        let downloads = transfers.clone();
        Self {
            list: Box::new(move |request| {
                BridgeListQueries::transfers(
                    list.clone(),
                    request.into(),
                    reporter.clone(),
                    list_answers::storage,
                )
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
            release_beside: Box::new(move |request, releases, top, upward| {
                Box::pin(beside.clone().storage_release_beside(
                    request.sort,
                    request.filter,
                    request.search,
                    releases,
                    top,
                    upward,
                ))
            }),
            extend_beside: Box::new(move |request, releases, anchor, top, upward| {
                Box::pin(extension.clone().storage_extend_beside(
                    request.sort,
                    request.filter,
                    request.search,
                    releases,
                    anchor,
                    top,
                    upward,
                ))
            }),
            release_position: Box::new(move |request, release| {
                Box::pin(position.clone().storage_release_position(
                    request.sort,
                    request.filter,
                    request.search,
                    release,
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
#[derive(Clone)]
pub struct PendingStorageAction {
    selection: Rc<()>,
    /// None for an export or a release's save, which every release allows.
    action: Option<BridgeReleaseStorageAction>,
    targets: Vec<String>,
}

/// The request whose rows the list shows, and the one asked for since.
struct ListRequests {
    /// The request of the rows on screen, which each read about the list's releases passes to
    /// core. While the list has no rows, the request it reads.
    shown: StorageListRequest,
    /// A sort, filter or search the person asked for since, whose rows the list doesn't have.
    asked: Option<StorageListRequest>,
}

impl ListRequests {
    /// Ask core about `request` from now on. Returns whether it lists the releases the request
    /// before it did.
    fn show(&mut self, request: StorageListRequest) -> bool {
        let same_releases = self.shown.same_releases(&request);
        *self = Self { shown: request, asked: None };
        same_releases
    }
}

/// What the store reads from its first request until [`StorageManagerStore::suspend`], which
/// drops it and so stops these reads.
struct OpenReads {
    list: Entity<StorageList>,
    requests: ListRequests,
    queues: Entity<StorageQueues>,
    _queue_reads: [ScreenSubscription; 3],
    selection_query: StorageSelectionQuery,
    selection_read: ScreenSubscription,
}

/// The releases the person picked last.
struct Picked {
    /// The release picked last, which the arrow keys act from.
    cursor: String,
    /// The release picked last without Shift, where a Shift gesture starts.
    anchor: String,
}

impl Picked {
    fn at(release: String) -> Self {
        Self { cursor: release.clone(), anchor: release }
    }
}

/// The read of the releases to select that runs, one at a time.
enum IdsRead {
    /// Select All's.
    All { _read: Task<()> },
    /// A Shift-click's range.
    Range {
        _read: Task<()>,
        /// The newest release a later Shift-click reached while the read ran.
        next: Option<String>,
    },
}

/// Core's answer about the selected releases, or the lack of one.
enum SelectionAnswer {
    /// Core has not answered for the request on screen and the selection. `sole` is the one
    /// release the last answer named, before the request or the selection changed.
    Unanswered {
        sole: Option<String>,
    },
    Answered(BridgeStorageSelection),
}

pub struct StorageManagerStore {
    reads: StorageManagerReads,
    unanswered: UnansweredCount,
    on_error: Rc<dyn Fn(BridgeError)>,
    /// None before the first request, and after [`Self::suspend`].
    open: Option<OpenReads>,
    /// Replaced as the person asks for another list and as the list shows it: a key's read
    /// made before either answers nothing.
    request_identity: Rc<()>,
    selected: BTreeSet<String>,
    picked: Option<Picked>,
    selection_identity: Rc<()>,
    answer: SelectionAnswer,
    ids_read: Option<IdsRead>,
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
            open: None,
            request_identity: Rc::new(()),
            selected: BTreeSet::new(),
            picked: None,
            selection_identity: Rc::new(()),
            answer: SelectionAnswer::Unanswered { sole: None },
            ids_read: None,
            confirming: None,
        }
    }

    /// Read the list under `request`. The rows on screen stay until the list has the new
    /// ones, and until then core is asked about the request of those rows.
    pub fn update(&mut self, request: StorageListRequest, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else {
            self.open_reads(request, cx);
            return;
        };
        let queries = (self.reads.list)(request.clone());
        open.list.update(cx, |list, cx| list.replace(queries, cx));
        if open.list.read(cx).has_window() {
            let same_releases = open.requests.shown.same_releases(&request);
            open.requests.asked = Some(request);
            self.request_identity = Rc::new(());
            self.end_what_another_list_ends(same_releases);
            cx.notify();
        } else {
            // With no rows on screen, there is nothing else to ask core about.
            let same_releases = open.requests.show(request);
            self.follow_shown_request(same_releases, cx);
        }
    }

    /// Start the list, the queues' reads and the selection's read under the first request.
    fn open_reads(&mut self, request: StorageListRequest, cx: &mut Context<Self>) {
        let queues = cx.new(|_| StorageQueues::default());
        let queue_reads = self.read_queues(&queues, cx);
        let queries = (self.reads.list)(request.clone());
        let unanswered = self.unanswered.clone();
        let on_error = self.on_error.clone();
        let list = cx.new(|cx| {
            let mut list = StorageList::new(
                queries,
                unanswered,
                |row| row.release.id.clone(),
                move |error| on_error(error),
            );
            list.open(cx);
            list
        });
        cx.observe(&list, |store, list, cx| {
            if list.read(cx).has_requested_window() {
                store.show_asked(cx);
            }
        })
        .detach();
        // A failed first read shows in the list's place; each later one is reported.
        cx.subscribe(&list, |store, _, failure: &ListReadFailed, _| {
            (store.on_error)(failure.0.clone())
        })
        .detach();
        let mut selection_read = ScreenSubscription::default();
        let selection_query = open_selection(
            &mut selection_read,
            &self.reads,
            &request,
            &self.unanswered,
            &self.on_error,
            cx,
        );
        self.open = Some(OpenReads {
            list,
            requests: ListRequests { shown: request, asked: None },
            queues,
            _queue_reads: queue_reads,
            selection_query,
            selection_read,
        });
        self.send_selection();
        cx.notify();
    }

    /// The list has the rows of what the person asked for last: ask core about them.
    fn show_asked(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else { return };
        if let Some(asked) = open.requests.asked.take() {
            let same_releases = open.requests.show(asked);
            self.follow_shown_request(same_releases, cx);
        }
    }

    /// Bring what waits on core up to the request now asked about. `same_releases` says whether
    /// it lists the releases the request before it did.
    fn follow_shown_request(&mut self, same_releases: bool, cx: &mut Context<Self>) {
        self.request_identity = Rc::new(());
        self.end_what_another_list_ends(same_releases);
        // Core's answer and the read that gives it follow the releases listed, not their order.
        if !same_releases {
            self.await_answer();
            self.reopen_selection(cx);
        }
        cx.notify();
    }

    /// Run `changed` as the list that `manager` reads changes. None before its first request.
    pub fn observe_list<T: 'static>(
        manager: &Entity<Self>,
        mut changed: impl FnMut(&mut T, &mut Context<T>) + 'static,
        cx: &mut Context<T>,
    ) -> Option<Subscription> {
        let list = manager.read(cx).open.as_ref()?.list.clone();
        Some(cx.observe(&list, move |view, _, cx| changed(view, cx)))
    }

    pub fn row<'a>(&self, position: usize, cx: &'a App) -> Option<&'a BridgeStorageRow> {
        self.open.as_ref()?.list.read(cx).row(position)
    }

    pub fn count<'a>(
        &self,
        cx: &'a App,
    ) -> Option<&'a LibraryListCount<BridgeTransfersListCountExtra>> {
        self.open.as_ref()?.list.read(cx).count()
    }

    /// How many rows the table lays out; see [`PaginatedList::stack_position_count`].
    pub fn stack_position_count(&self, cx: &App) -> usize {
        self.open.as_ref().map_or(0, |open| open.list.read(cx).stack_position_count())
    }

    /// The failure of the list's first read, which leaves it nothing to show.
    pub fn initial_list_error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        self.open.as_ref()?.list.read(cx).initial_error()
    }

    /// Read the list again after its first read failed.
    pub fn retry_list(&self, cx: &mut App) {
        if let Some(open) = &self.open {
            open.list.update(cx, |list, cx| list.retry(cx));
        }
    }

    pub fn set_visible(
        &self,
        range: Range<usize>,
        anchor: Option<ListAnchor<String>>,
        cx: &mut App,
    ) {
        if let Some(open) = &self.open {
            open.list.update(cx, |list, _| list.set_visible(range, anchor));
        }
    }

    pub fn anchor_position(&self, cx: &App) -> Option<(usize, Pixels)> {
        self.open.as_ref()?.list.read(cx).anchor_position()
    }

    pub fn queues(&self) -> Option<&Entity<StorageQueues>> {
        self.open.as_ref().map(|open| &open.queues)
    }

    pub fn selected(&self) -> &BTreeSet<String> {
        &self.selected
    }

    /// Select `selected` as one gesture of the person's: the one release of a selection of one
    /// is the release picked last.
    pub fn select(&mut self, selected: BTreeSet<String>, cx: &mut Context<Self>) {
        let picked = match selected.first() {
            Some(release) if selected.len() == 1 => Some(Picked::at(release.clone())),
            Some(_) | None => None,
        };
        self.pick(picked, selected, cx);
    }

    /// Select `release` alone, unless the selection holds it.
    pub fn select_unless_selected(&mut self, release: String, cx: &mut Context<Self>) {
        if !self.selected.contains(&release) {
            self.select(BTreeSet::from([release]), cx);
        }
    }

    /// Add `release` to the selection, or take it out.
    pub fn set_release_selected(
        &mut self,
        release: String,
        selected: bool,
        cx: &mut Context<Self>,
    ) {
        let mut releases = self.selected.clone();
        if selected {
            releases.insert(release.clone());
        } else {
            releases.remove(&release);
        }
        self.pick(Some(Picked::at(release)), releases, cx);
    }

    /// A Shift-click reached `release`: pick it, and select the releases from the anchor to it
    /// once core lists them. While core still lists a range, the click's range waits for it.
    pub fn extend_to(&mut self, release: String, cx: &mut Context<Self>) {
        let anchor = self.reach(release.clone());
        match &mut self.ids_read {
            Some(IdsRead::Range { next, .. }) => *next = Some(release),
            Some(IdsRead::All { .. }) | None => self.read_range(anchor, release, cx),
        }
    }

    /// Take what a Shift press of an arrow key read: pick its release, and select its range,
    /// the releases from the anchor to it, in place of the selection.
    pub fn take_extension(
        &mut self,
        extension: BridgeStorageListExtension,
        cx: &mut Context<Self>,
    ) {
        self.reach(extension.release.release_id);
        self.ids_read = None;
        self.set_selection(extension.range.into_iter().collect(), cx);
    }

    /// Move the release picked last to `release` for a Shift gesture, and answer the anchor its
    /// range starts from: `release` itself when the person picked none.
    fn reach(&mut self, release: String) -> String {
        let anchor = match self.picked.take() {
            Some(picked) => picked.anchor,
            None => release.clone(),
        };
        self.picked = Some(Picked { cursor: release, anchor: anchor.clone() });
        anchor
    }

    pub fn select_all(&mut self, cx: &Context<Self>) {
        let Some(open) = &self.open else { return };
        let shown = &open.requests.shown;
        let ids = (self.reads.ids)(shown.filter, shown.search.clone());
        let read = answer_command(&self.unanswered, ids, cx, |store, answer, cx| {
            store.ids_read = None;
            match answer {
                CommandAnswer::Returned(ids) => store.pick(None, ids.into_iter().collect(), cx),
                CommandAnswer::Failed(error) => (store.on_error)(error),
            }
        });
        self.ids_read = Some(IdsRead::All { _read: read });
    }

    /// The releases the arrow keys move from: the one picked last, or the selected releases when
    /// the person picked none.
    pub fn releases_to_move_from(&self) -> Vec<String> {
        match &self.picked {
            Some(picked) => vec![picked.cursor.clone()],
            None => self.selected.iter().cloned().collect(),
        }
    }

    /// The release picked last.
    pub fn picked_release(&self) -> Option<&str> {
        Some(self.picked.as_ref()?.cursor.as_str())
    }

    /// Read the release an arrow key picks: the one beside `releases` going down the list, or up
    /// it when `upward`, and the first at or past the position `top` when the list shows none of
    /// them. None while the list shows no rows. The read answers none when there is no such
    /// release, the person asked for another list or the list showed it, or the read failed,
    /// which the store reports.
    pub fn release_beside(
        &self,
        releases: Vec<String>,
        top: usize,
        upward: bool,
        cx: &Context<Self>,
    ) -> Option<Task<Option<BridgeStorageListRelease>>> {
        let request = self.request_on_screen(cx)?.clone();
        let top = u64::try_from(top).expect("a position of the list fits in 64 bits");
        let read = (self.reads.release_beside)(request, releases, top, upward);
        Some(self.counted_read(read, cx))
    }

    /// Read what a Shift press of an arrow key selects: the release [`Self::release_beside`]
    /// answers for the same arguments, and the releases to it from the one picked last without
    /// Shift, or it alone when the person picked none. One read answers both, so they agree.
    /// None, and a read that answers none, as for [`Self::release_beside`].
    pub fn extend_beside(
        &self,
        releases: Vec<String>,
        top: usize,
        upward: bool,
        cx: &Context<Self>,
    ) -> Option<Task<Option<BridgeStorageListExtension>>> {
        let request = self.request_on_screen(cx)?.clone();
        let anchor = self.picked.as_ref().map(|picked| picked.anchor.clone());
        let top = u64::try_from(top).expect("a position of the list fits in 64 bits");
        let read = (self.reads.extend_beside)(request, releases, anchor, top, upward);
        Some(self.counted_read(read, cx))
    }

    /// Read where the list shows `release`, for the Menu key. None while the list shows no
    /// rows. The read answers none when the list does not show the release, the person asked
    /// for another list or the list showed it, or the read failed, which the store reports.
    pub fn release_listed(
        &self,
        release: String,
        cx: &Context<Self>,
    ) -> Option<Task<Option<BridgeStorageListRelease>>> {
        let request = self.request_on_screen(cx)?.clone();
        let read = (self.reads.release_position)(request, release.clone());
        let listed = Box::pin(async move {
            let position = read.await?;
            Ok(position.map(|position| BridgeStorageListRelease { release_id: release, position }))
        });
        Some(self.counted_read(listed, cx))
    }

    /// The request of the rows on screen. None while the list shows none.
    fn request_on_screen(&self, cx: &App) -> Option<&StorageListRequest> {
        let open = self.open.as_ref()?;
        open.list.read(cx).has_window().then_some(&open.requests.shown)
    }

    /// Run `read` of the list on screen, counted until it answers.
    fn counted_read<Found: 'static>(
        &self,
        read: Answer<Option<Found>>,
        cx: &Context<Self>,
    ) -> Task<Option<Found>> {
        let asked = self.request_identity.clone();
        let found =
            counted_find(&self.unanswered, read, cx, |store, error, _| (store.on_error)(error));
        answer_while_current(found, cx, move |store, _| Rc::ptr_eq(&store.request_identity, &asked))
    }

    fn pick(&mut self, picked: Option<Picked>, selected: BTreeSet<String>, cx: &mut Context<Self>) {
        self.ids_read = None;
        self.picked = picked;
        self.set_selection(selected, cx);
    }

    fn set_selection(&mut self, selected: BTreeSet<String>, cx: &mut Context<Self>) {
        if selected != self.selected {
            self.invalidate_selection();
            self.selected = selected;
            self.send_selection();
            cx.notify();
        }
    }

    /// Select the range from `anchor` to `end` once core lists it, then read the range to the
    /// release a later Shift-click reached meanwhile.
    fn read_range(&mut self, anchor: String, end: String, cx: &Context<Self>) {
        let Some(open) = &self.open else { return };
        let ids = (self.reads.ids_between)(open.requests.shown.clone(), anchor.clone(), end);
        let read = answer_command(&self.unanswered, ids, cx, move |store, answer, cx| {
            let next = match store.ids_read.take() {
                Some(IdsRead::Range { next, .. }) => next,
                Some(IdsRead::All { .. }) | None => {
                    unreachable!("a range's read is dropped before another read takes its place")
                }
            };
            match answer {
                CommandAnswer::Returned(ids) => {
                    store.set_selection(ids.into_iter().collect(), cx);
                    if let Some(next) = next {
                        store.read_range(anchor, next, cx);
                    }
                }
                CommandAnswer::Failed(error) => (store.on_error)(error),
            }
        });
        self.ids_read = Some(IdsRead::Range { _read: read, next: None });
    }

    /// Whether core has answered about the selection as it is now.
    pub fn selection_answered(&self) -> bool {
        matches!(self.answer, SelectionAnswer::Answered(_))
    }

    pub fn held_selection(&self) -> Option<&BridgeHeldStorageSelection> {
        match &self.answer {
            SelectionAnswer::Answered(answer) => answer.held.as_ref(),
            SelectionAnswer::Unanswered { .. } => None,
        }
    }

    /// The one selected release the list holds. While core owes the answer about a new
    /// selection, filter or search, it is the last answer's, and [`Self::held_selection`] has
    /// none for an action to run over.
    pub fn sole_release(&self) -> Option<&str> {
        match &self.answer {
            SelectionAnswer::Answered(answer) => {
                Some(answer.held.as_ref()?.sole.as_ref()?.release_id.as_str())
            }
            SelectionAnswer::Unanswered { sole } => sole.as_deref(),
        }
    }

    pub fn begin_action(&self, action: BridgeReleaseStorageAction) -> Option<PendingStorageAction> {
        self.held_selection()?.actions.contains(&action).then(|| self.pending(Some(action)))?
    }

    /// The selection an export or a release's save is about to write.
    pub fn begin_output(&self) -> Option<PendingStorageAction> {
        self.pending(None)
    }

    fn pending(&self, action: Option<BridgeReleaseStorageAction>) -> Option<PendingStorageAction> {
        Some(PendingStorageAction {
            selection: self.selection_identity.clone(),
            action,
            targets: self.held_selection()?.release_ids.clone(),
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
        if self.open.is_none() {
            return;
        }
        self.confirming = Some((pending, Box::new(on_valid)));
        self.reopen_selection(cx);
    }

    pub fn suspend(&mut self, cx: &mut Context<Self>) {
        self.invalidate_selection();
        // No read follows the selection now, so no release is known to be in a list.
        self.answer = SelectionAnswer::Unanswered { sole: None };
        self.request_identity = Rc::new(());
        // The next request starts a list of its own, so that no row of this one shows under it.
        if let Some(open) = self.open.take() {
            open.list.update(cx, |list, _| drop(list.suspend()));
        }
        cx.notify();
    }

    /// Start the reads of the three queues into `queues`.
    fn read_queues(
        &self,
        queues: &Entity<StorageQueues>,
        cx: &mut Context<Self>,
    ) -> [ScreenSubscription; 3] {
        let mut reads: [ScreenSubscription; 3] = Default::default();
        queues.update(cx, |_, cx| {
            open_queue(
                &mut reads[0],
                (self.reads.upload_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.uploads,
            );
            open_queue(
                &mut reads[1],
                (self.reads.download_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.downloads,
            );
            open_queue(
                &mut reads[2],
                (self.reads.output_queue)(),
                &self.unanswered,
                &self.on_error,
                cx,
                |queues| &mut queues.outputs,
            );
        });
        reads
    }

    /// End what waits on the list or the selection as they are: a read of the releases to
    /// select, and an action whose confirmation or folder prompt is open.
    fn end_pending_actions(&mut self) {
        self.ids_read = None;
        self.confirming = None;
        self.selection_identity = Rc::new(());
    }

    /// End what waits on the list as it was, for a request for another list. A list of the same
    /// releases in another order ends only the read of a Shift range, which follows that order.
    fn end_what_another_list_ends(&mut self, same_releases: bool) {
        if !same_releases {
            self.end_pending_actions();
        } else if matches!(self.ids_read, Some(IdsRead::Range { .. })) {
            self.ids_read = None;
        }
    }

    fn invalidate_selection(&mut self) {
        self.end_pending_actions();
        self.await_answer();
    }

    /// Core owes another answer. The inspector stays on its release until that one comes.
    fn await_answer(&mut self) {
        let sole = self.sole_release().map(str::to_owned);
        self.answer = SelectionAnswer::Unanswered { sole };
    }

    /// Read the selection under the request on screen again, in place of the read that runs.
    fn reopen_selection(&mut self, cx: &Context<Self>) {
        let Some(open) = &mut self.open else { return };
        open.selection_query = open_selection(
            &mut open.selection_read,
            &self.reads,
            &open.requests.shown,
            &self.unanswered,
            &self.on_error,
            cx,
        );
        self.send_selection();
    }

    fn send_selection(&mut self) {
        let Some(open) = &mut self.open else { return };
        match (open.selection_query.set_selected)(self.selected.iter().cloned().collect()) {
            Ok(()) => open.selection_read.expect_answer(&self.unanswered),
            Err(error) => {
                drop(open.selection_read.stop());
                self.answer = SelectionAnswer::Unanswered { sole: None };
                self.confirming = None;
                (self.on_error)(error);
            }
        }
    }

    fn take_selection(&mut self, answer: Result<BridgeStorageSelection, BridgeError>) -> Delivery {
        match answer {
            Ok(answer)
                if answer.asked.len() == self.selected.len()
                    && answer.asked.iter().all(|id| self.selected.contains(id)) =>
            {
                let changed = !matches!(
                    &self.answer,
                    SelectionAnswer::Answered(last) if *last == answer
                );
                if let Some((pending, apply)) = self.confirming.take() {
                    if let Some(held) = answer.held.as_ref().filter(|held| {
                        pending.action.is_none_or(|action| held.actions.contains(&action))
                    }) {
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
                self.answer = SelectionAnswer::Answered(answer);
                return if changed { Delivery::Changed } else { Delivery::Unchanged };
            }
            Ok(_) => return Delivery::Stale,
            Err(error) => {
                self.confirming = None;
                self.answer = SelectionAnswer::Unanswered { sole: None };
                (self.on_error)(error);
            }
        }
        Delivery::Changed
    }
}

/// Start `read` on core's answers about the selection under `request`, in place of the read
/// it runs.
fn open_selection(
    read: &mut ScreenSubscription,
    reads: &StorageManagerReads,
    request: &StorageListRequest,
    count: &UnansweredCount,
    on_error: &Rc<dyn Fn(BridgeError)>,
    cx: &Context<StorageManagerStore>,
) -> StorageSelectionQuery {
    drop(read.stop());
    let query = (reads.selection)(request.filter, request.search.clone());
    let on_error = on_error.clone();
    read.start_filtered(
        query.values.clone(),
        count,
        cx,
        StorageManagerStore::take_selection,
        move |error| on_error(error),
    );
    query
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
