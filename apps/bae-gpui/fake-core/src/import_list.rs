use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCandidateAction, BridgeError, BridgeImportFastValue,
    BridgeImportFastValueChange, BridgeImportListCount, BridgeImportListExtension,
    BridgeImportListFolds, BridgeImportListItem, BridgeImportListOpening, BridgeImportListOrder,
    BridgeImportListRelease, BridgeImportListRequest, BridgeImportListReveal, BridgeImportListView,
    BridgeImportListViewChange, BridgeImportQueueSummary, BridgePendingFilter,
    BridgePendingFilterEntry, BridgeSelectionActionFailure, BridgeSelectionActionProgress,
    BridgeSelectionSummary, BridgeTriageTab, BridgeTriageTabCounts, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    BesideRows, ImportAnswer, ImportKeys, ImportListHandle, ImportListQueries,
    ImportSelectionQuery, LibraryListCount,
};
use bae_gpui_bae_kit_store::{LatestStream, PulledValues};
use bae_gpui_services::import_list_slot::candidate_key;

use crate::{
    beside::{extend_beside, release_beside},
    list_reads::{live_list_reads, Changes},
    FakeAnswers, FakeStream, OwedAnswers, PullQueue, RecordedCall,
};

#[derive(Clone)]
pub struct FakeImportListPage {
    pub rows: Vec<BridgeImportListItem>,
    pub count: BridgeImportListCount,
}

type KeyInView = (BridgeImportListRequest, Vec<u8>);
type SelectionInView = (BridgeImportListRequest, ImportKeys);

#[derive(Clone, Default)]
pub struct FakeImportListFixtures {
    pub pages: FakeAnswers<BridgeImportListRequest, FakeImportListPage>,
    pub summary: Option<BridgeImportQueueSummary>,
    pub filters: Option<Vec<BridgePendingFilterEntry>>,
    /// How far a bulk action over the selection has got as its stream opens.
    pub bulk_progress: Option<BridgeSelectionActionProgress>,
    pub selection: FakeAnswers<ImportKeys, BridgeSelectionSummary>,
    pub change: FakeAnswers<
        (BridgeImportListRequest, BridgeImportListRequest, ImportKeys),
        BridgeImportListViewChange,
    >,
    pub reveal: FakeAnswers<KeyInView, Option<BridgeImportListReveal>>,
    pub identifying: FakeAnswers<BridgeImportListOrder, Option<Vec<u8>>>,
    pub keys: FakeAnswers<BridgeImportListRequest, ImportKeys>,
    pub range: FakeAnswers<(BridgeImportListRequest, Vec<u8>, Vec<u8>), ImportKeys>,
    pub folders: FakeAnswers<SelectionInView, ImportKeys>,
    pub combine: FakeAnswers<SelectionInView, Vec<u8>>,
    pub separate: FakeAnswers<SelectionInView, ImportKeys>,
    pub action: FakeAnswers<
        (BridgeImportListRequest, BridgeCandidateAction, ImportKeys),
        Vec<BridgeSelectionActionFailure>,
    >,
}

impl FakeImportListFixtures {
    /// What the import list of an empty library answers when it first opens.
    pub(super) fn empty_library() -> Self {
        let mut fixtures = Self {
            summary: Some(BridgeImportQueueSummary {
                has_watched_folders: false,
                has_groups: false,
            }),
            filters: Some(Vec::new()),
            ..Self::default()
        };
        fixtures.selection.set(
            Vec::new(),
            vec![Ok(BridgeSelectionSummary { count: 0, single: None, offers: Vec::new() })],
        );
        let request = BridgeImportListRequest {
            view: BridgeImportListView {
                tab: BridgeTriageTab::Pending,
                filter_text: String::new(),
                pending_filter: BridgePendingFilter::All,
                order: BridgeImportListOrder::NewestFirst,
            },
            folds: BridgeImportListFolds::Only { groups: Vec::new() },
        };
        let page = FakeImportListPage {
            rows: Vec::new(),
            count: BridgeImportListCount {
                rows: 0,
                narrowed: None,
                tabs: BridgeTriageTabCounts { pending: 0, done: 0, skipped: 0 },
            },
        };
        fixtures.pages.set(request, vec![Ok(page)]);
        fixtures
    }
}

pub struct FakeImportList {
    line: OwedAnswers,
    fixtures: FakeImportListFixtures,
    progress: RefCell<Weak<FakeStream<BridgeImportFastValueChange>>>,
    selection: RefCell<Weak<PullQueue<BridgeSelectionSummary>>>,
    /// What each request answers from since [`Self::deliver`] or [`Self::fail`], by the
    /// request's words.
    delivered: Arc<Mutex<HashMap<String, Result<Window, BridgeError>>>>,
    changes: Changes,
}

/// What a list's window and its count answer from.
type Window = (Arc<[BridgeImportListItem]>, LibraryListCount<BridgeImportListCount>);

/// Each release `rows` shows, and where.
fn listed_releases(rows: &[BridgeImportListItem]) -> Vec<BridgeImportListRelease> {
    rows.iter()
        .enumerate()
        .filter_map(|(at, row)| {
            let candidate_key = candidate_key(row)?.to_vec();
            Some(BridgeImportListRelease { candidate_key, position: at as u64 })
        })
        .collect()
}

fn window(page: FakeImportListPage) -> Window {
    let count = LibraryListCount {
        rows: page.count.rows as usize,
        items: page.count.rows as usize,
        extra: page.count,
    };
    (page.rows.into(), count)
}

/// A closure that makes `$fake`'s command `$name` through `$send`, `call` for a read and `save`
/// for a save.
macro_rules! command {
    ($fake:ident.$send:ident, $field:ident, $name:literal, $arg:pat => $key:expr) => {{
        let fake = $fake.clone();
        Box::new(move |$arg| fake.$send($name, &$key, &fake.fixtures.$field))
    }};
    ($fake:ident.$send:ident, $field:ident, $name:literal, ($($args:ident),+)) => {{
        let fake = $fake.clone();
        Box::new(move |$($args),+| fake.$send($name, &($($args),+), &fake.fixtures.$field))
    }};
}

impl FakeImportList {
    pub fn new(line: OwedAnswers, fixtures: FakeImportListFixtures) -> Rc<Self> {
        Rc::new(Self {
            line,
            fixtures,
            progress: RefCell::default(),
            selection: RefCell::default(),
            delivered: Arc::default(),
            changes: Changes::default(),
        })
    }

    /// The list under `request` is `page` now, which its open reads answer again with.
    pub fn deliver(&self, request: &BridgeImportListRequest, page: FakeImportListPage) {
        self.answer_from(request, Ok(window(page)));
    }

    /// The open selection read answers `summary` now.
    pub fn deliver_selection(&self, summary: BridgeSelectionSummary) {
        let source = self.selection.borrow().upgrade().expect("the selection is being read");
        source.owe(Ok(summary));
    }

    /// The list under `request` fails to read now, as its open reads answer.
    pub fn fail(&self, request: &BridgeImportListRequest, error: BridgeError) {
        self.answer_from(request, Err(error));
    }

    fn answer_from(&self, request: &BridgeImportListRequest, answer: Result<Window, BridgeError>) {
        self.delivered.lock().unwrap().insert(format!("{request:?}"), answer);
        self.changes.changed();
    }

    pub fn handle(self: &Rc<Self>) -> ImportListHandle {
        let list = self.clone();
        let summary = self.clone();
        let filters = self.clone();
        let selection = self.clone();
        let progress = self.clone();
        let changes = self.clone();
        let releases = self.clone();
        let extensions = self.clone();
        ImportListHandle {
            queries: Box::new(move |request| list.queries(request)),
            summary: Box::new(move || {
                let source = PullQueue::new(&summary.line, "subscribe_summary");
                source.owe(summary.fixtures.summary.clone().ok_or_else(|| {
                    BridgeError::internal("The fixture has no import list summary")
                }));
                PulledValues::map(source, std::convert::identity)
            }),
            filter_entries: Box::new(move || {
                let source = PullQueue::new(&filters.line, "subscribe_filter_entries");
                source.owe(filters.fixtures.filters.clone().ok_or_else(|| {
                    BridgeError::internal("The fixture has no import filter entries")
                }));
                PulledValues::map(source, std::convert::identity)
            }),
            selection: Box::new(move || selection.selection()),
            view_change: Box::new(move |before, after, keys, top| {
                changes.view_change(before, after, keys, top)
            }),
            reveal_candidate: command!(self.call, reveal, "reveal_candidate", (request, key)),
            release_beside: Box::new(move |request, keys, top, upward| {
                releases.release_beside(request, keys, top, upward)
            }),
            extend_beside: Box::new(move |request, keys, anchor, top, upward| {
                extensions.extend_beside(request, keys, anchor, top, upward)
            }),
            first_identifying_candidate: command!(
                self.call, identifying, "first_identifying_candidate", order => order
            ),
            keys: command!(self.call, keys, "keys", request => request),
            keys_between: command!(self.call, range, "keys_between", (request, from, to)),
            selection_source_folders: command!(
                self.call,
                folders,
                "selection_source_folders",
                (request, keys)
            ),
            combine_selection: command!(self.save, combine, "combine_selection", (request, keys)),
            separate_selection: command!(
                self.save,
                separate,
                "separate_selection",
                (request, keys)
            ),
            selection_action_progress: Box::new(move |report, cx| {
                let source = FakeStream::new(&progress.line, "selection_action_progress");
                progress.progress.replace(Arc::downgrade(&source));
                if let Some(progress) = progress.fixtures.bulk_progress {
                    source.owe(Ok(vec![BridgeImportFastValueChange {
                        key: Vec::new(),
                        value: Some(BridgeImportFastValue::SelectionActionProgress { progress }),
                    }]));
                }
                LatestStream::bulk_action_progress(
                    source,
                    BugReports::new(Arc::new(RecordingBugReporter::default())),
                    move |error, cx| report(error, cx),
                    cx,
                )
            }),
            run_selection_action: command!(
                self.save,
                action,
                "run_selection_action",
                (request, action, keys)
            ),
        }
    }

    pub fn progress(&self) -> Option<Arc<FakeStream<BridgeImportFastValueChange>>> {
        self.progress.borrow().upgrade()
    }

    fn call<K: PartialEq + std::fmt::Debug, V: Clone + 'static>(
        &self,
        name: &'static str,
        key: &K,
        answers: &FakeAnswers<K, V>,
    ) -> ImportAnswer<V> {
        let (line, arguments, answer) = self.command_parts(name, key, answers);
        Box::pin(async move { line.call(name, &arguments, || answer).await })
    }

    fn save<K: PartialEq + std::fmt::Debug, V: Clone + 'static>(
        &self,
        name: &'static str,
        key: &K,
        answers: &FakeAnswers<K, V>,
    ) -> ImportAnswer<V> {
        let (line, arguments, answer) = self.command_parts(name, key, answers);
        Box::pin(async move { line.write(name, &arguments, || answer).await })
    }

    /// The line a command waits in, the arguments it records and the answer the test gave it.
    fn command_parts<K: PartialEq + std::fmt::Debug, V: Clone>(
        &self,
        name: &'static str,
        key: &K,
        answers: &FakeAnswers<K, V>,
    ) -> (OwedAnswers, String, Result<V, BridgeError>) {
        (self.line.clone(), format!("{key:?}"), answers.first(name, key))
    }

    fn selection(self: &Rc<Self>) -> ImportSelectionQuery {
        let source = PullQueue::new(&self.line, "subscribe_selection");
        self.selection.replace(Arc::downgrade(&source));
        let answer = source.clone();
        let fake = self.clone();
        ImportSelectionQuery {
            set_selected: Box::new(move |selected| {
                fake.line.record(&RecordedCall::new(
                    "import_selection.set_selected",
                    &format!("{selected:?}"),
                ))?;
                answer.expect_answer();
                answer.owe(fake.fixtures.selection.first("subscribe_selection", &selected));
                Ok(())
            }),
            values: PulledValues::map(source, std::convert::identity),
        }
    }

    /// The view change the test gave, and for one that keeps the person's place, where the page
    /// the list under `after` answers from has `top`'s release.
    fn view_change(
        &self,
        before: BridgeImportListRequest,
        after: BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        top: Option<Vec<u8>>,
    ) -> ImportAnswer<BridgeImportListViewChange> {
        let page = self.page(&after);
        self.line.record_infallible_with("view_change.top", &format!("{top:?}"));
        let asked = (before, after, keys);
        let (line, arguments, answer) =
            self.command_parts("view_change", &asked, &self.fixtures.change);
        Box::pin(async move {
            let answer = answer.and_then(|mut change| {
                if let BridgeImportListOpening::InPlace { position } = &mut change.opening {
                    let (rows, _) = page()?;
                    *position = top.and_then(|top| {
                        let at = rows.iter().position(|row| candidate_key(row) == Some(&top[..]));
                        at.map(|at| at as u64)
                    });
                }
                Ok(change)
            });
            line.call("view_change", &arguments, || answer).await
        })
    }

    /// The release an arrow key picks in the page the list under `request` answers from.
    fn release_beside(
        &self,
        request: BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListRelease>> {
        let page = self.page(&request);
        let (line, arguments) =
            (self.line.clone(), format!("{:?}", (&request, &keys, top, upward)));
        Box::pin(async move {
            let answer = page().map(|(rows, _)| {
                release_beside(
                    &listed_releases(&rows),
                    |release| keys.contains(&release.candidate_key),
                    |release| release.position,
                    top,
                    upward,
                )
            });
            line.call("release_beside", &arguments, || answer).await
        })
    }

    /// What a Shift press of an arrow key selects in the page the list under `request` answers
    /// from.
    fn extend_beside(
        &self,
        request: BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        anchor: Option<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> ImportAnswer<Option<BridgeImportListExtension>> {
        let page = self.page(&request);
        let (line, arguments) =
            (self.line.clone(), format!("{:?}", (&request, &keys, &anchor, top, upward)));
        Box::pin(async move {
            let answer = page().map(|(rows, _)| {
                extend_beside(
                    &listed_releases(&rows),
                    |release| keys.contains(&release.candidate_key),
                    |release| anchor.as_ref() == Some(&release.candidate_key),
                    |release| release.position,
                    top,
                    upward,
                )
                .map(|(release, range)| BridgeImportListExtension {
                    release,
                    range: range.into_iter().map(|release| release.candidate_key).collect(),
                    // The GPUI app takes no release out: its range replaces the one before it.
                    left: None,
                })
            });
            line.call("extend_beside", &arguments, || answer).await
        })
    }

    /// What the list under `request` answers from, as it is when asked.
    fn page(
        &self,
        request: &BridgeImportListRequest,
    ) -> impl Fn() -> Result<Window, BridgeError> + Clone {
        let fixture = self.fixtures.pages.first("subscribe_list_view", request).map(window);
        let (delivered, asked) = (self.delivered.clone(), format!("{request:?}"));
        move || match delivered.lock().unwrap().get(&asked) {
            Some(answer) => answer.clone(),
            None => fixture.clone(),
        }
    }

    fn queries(&self, request: BridgeImportListRequest) -> ImportListQueries {
        let key = format!("{request:?}");
        let current = self.page(&request);
        let counted = current.clone();
        live_list_reads(
            &self.line,
            &self.changes,
            "import_list_view",
            key,
            move || current().map(|(rows, _)| rows),
            |_, _, _: &[()]| BesideRows::Nothing,
            move || counted().map(|(_, count)| count),
            None,
            None,
            Some(|a, b| candidate_key(a) == candidate_key(b)),
        )
    }
}
