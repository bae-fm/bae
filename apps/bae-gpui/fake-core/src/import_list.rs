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
    BridgeSelectionSummary, BridgeTriageTab, BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::{
    ActionFeed, BesideRows, ImportAnswer, ImportErrorReporter, ImportKeys, ImportListCalls,
    ImportListQueries, ImportSelectionQuery, LibraryListCount,
};
use bae_gpui_bae_kit_store::{LatestStream, PulledValues};
use bae_gpui_services::import_list_slot::candidate_key;
use gpui::App;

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

    pub fn calls(self: &Rc<Self>) -> Rc<dyn ImportListCalls> {
        Rc::new(FakeImportCalls(self.clone()))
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
}

/// The calls on a fake import list, which the test keeps to drive it.
struct FakeImportCalls(Rc<FakeImportList>);

impl ImportListCalls for FakeImportCalls {
    fn queries(&self, request: BridgeImportListRequest) -> ImportListQueries {
        let key = format!("{request:?}");
        let current = self.0.page(&request);
        let counted = current.clone();
        live_list_reads(
            &self.0.line,
            &self.0.changes,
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

    fn summary(&self) -> Arc<PulledValues<BridgeImportQueueSummary>> {
        let source = PullQueue::new(&self.0.line, "subscribe_summary");
        source.owe(
            self.0
                .fixtures
                .summary
                .clone()
                .ok_or_else(|| BridgeError::internal("The fixture has no import list summary")),
        );
        PulledValues::map(source, std::convert::identity)
    }

    fn filter_entries(&self) -> Arc<PulledValues<Vec<BridgePendingFilterEntry>>> {
        let source = PullQueue::new(&self.0.line, "subscribe_filter_entries");
        source.owe(
            self.0
                .fixtures
                .filters
                .clone()
                .ok_or_else(|| BridgeError::internal("The fixture has no import filter entries")),
        );
        PulledValues::map(source, std::convert::identity)
    }

    fn selection(&self) -> ImportSelectionQuery {
        let source = PullQueue::new(&self.0.line, "subscribe_selection");
        self.0.selection.replace(Arc::downgrade(&source));
        let answer = source.clone();
        let fake = self.0.clone();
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
        let page = self.0.page(&after);
        self.0.line.record_infallible_with("view_change.top", &format!("{top:?}"));
        let asked = (before, after, keys);
        let (line, arguments, answer) =
            self.0.command_parts("view_change", &asked, &self.0.fixtures.change);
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
        let page = self.0.page(&request);
        let (line, arguments) =
            (self.0.line.clone(), format!("{:?}", (&request, &keys, top, upward)));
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
        let page = self.0.page(&request);
        let (line, arguments) =
            (self.0.line.clone(), format!("{:?}", (&request, &keys, &anchor, top, upward)));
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

    fn selection_action_progress(
        &self,
        bugs: BugReports,
        report: ImportErrorReporter,
        cx: &App,
    ) -> ActionFeed {
        let source = FakeStream::new(&self.0.line, "selection_action_progress");
        self.0.progress.replace(Arc::downgrade(&source));
        if let Some(progress) = self.0.fixtures.bulk_progress {
            source.owe(Ok(vec![BridgeImportFastValueChange {
                key: Vec::new(),
                value: Some(BridgeImportFastValue::SelectionActionProgress { progress }),
            }]));
        }
        LatestStream::bulk_action_progress(source, bugs, move |error, cx| report(error, cx), cx)
    }

    fn reveal_candidate(
        &self,
        request: BridgeImportListRequest,
        key: Vec<u8>,
    ) -> ImportAnswer<Option<BridgeImportListReveal>> {
        self.0.call("reveal_candidate", &(request, key), &self.0.fixtures.reveal)
    }

    fn first_identifying_candidate(
        &self,
        order: BridgeImportListOrder,
    ) -> ImportAnswer<Option<Vec<u8>>> {
        self.0.call("first_identifying_candidate", &order, &self.0.fixtures.identifying)
    }

    fn keys(&self, request: BridgeImportListRequest) -> ImportAnswer<ImportKeys> {
        self.0.call("keys", &request, &self.0.fixtures.keys)
    }

    fn keys_between(
        &self,
        request: BridgeImportListRequest,
        from: Vec<u8>,
        to: Vec<u8>,
    ) -> ImportAnswer<ImportKeys> {
        self.0.call("keys_between", &(request, from, to), &self.0.fixtures.range)
    }

    fn selection_source_folders(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys> {
        self.0.call("selection_source_folders", &(request, keys), &self.0.fixtures.folders)
    }

    fn combine_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<u8>> {
        self.0.save("combine_selection", &(request, keys), &self.0.fixtures.combine)
    }

    fn separate_selection(
        &self,
        request: BridgeImportListRequest,
        keys: ImportKeys,
    ) -> ImportAnswer<ImportKeys> {
        self.0.save("separate_selection", &(request, keys), &self.0.fixtures.separate)
    }

    fn run_selection_action(
        &self,
        request: BridgeImportListRequest,
        action: BridgeCandidateAction,
        keys: ImportKeys,
    ) -> ImportAnswer<Vec<BridgeSelectionActionFailure>> {
        self.0.save("run_selection_action", &(request, action, keys), &self.0.fixtures.action)
    }
}
