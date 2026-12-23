use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeError, BridgeImportFastValueChange, BridgeImportListCount,
    BridgeImportListItem, BridgeImportListOrder, BridgeImportListRequest, BridgeImportListReveal,
    BridgeImportListViewChange, BridgeImportQueueSummary, BridgePendingFilterEntry,
    BridgeSelectionActionFailure, BridgeSelectionSummary, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ImportAnswer, ImportKeys, ImportListHandle, ImportListQueries, ImportSelectionQuery,
    LibraryListCount, ListViewDelivery, ListViewQuery,
};
use bae_gpui_bae_kit_store::{LatestStream, PulledValues};

use crate::{FakeAnswers, FakeStream, OwedAnswers, PullQueue, RecordedCall};

#[derive(Clone)]
pub struct FakeImportListPage {
    pub rows: Vec<BridgeImportListItem>,
    pub count: BridgeImportListCount,
}

type KeyInView = (BridgeImportListRequest, Vec<u8>);
type SelectionInView = (BridgeImportListRequest, ImportKeys);

#[derive(Default)]
pub struct FakeImportListFixtures {
    pub pages: FakeAnswers<BridgeImportListRequest, FakeImportListPage>,
    pub summary: Option<BridgeImportQueueSummary>,
    pub filters: Option<Vec<BridgePendingFilterEntry>>,
    pub selection: FakeAnswers<ImportKeys, BridgeSelectionSummary>,
    pub change: FakeAnswers<
        (BridgeImportListRequest, BridgeImportListRequest, ImportKeys),
        BridgeImportListViewChange,
    >,
    pub reveal: FakeAnswers<KeyInView, Option<BridgeImportListReveal>>,
    pub position: FakeAnswers<KeyInView, Option<u64>>,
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

pub struct FakeImportList {
    line: OwedAnswers,
    fixtures: FakeImportListFixtures,
    progress: RefCell<Weak<FakeStream<BridgeImportFastValueChange>>>,
}

macro_rules! command {
    ($fake:ident, $field:ident, $name:literal, $arg:pat => $key:expr) => {{
        let fake = $fake.clone();
        Box::new(move |$arg| fake.call($name, &$key, &fake.fixtures.$field))
    }};
    ($fake:ident, $field:ident, $name:literal, ($($args:ident),+)) => {{
        let fake = $fake.clone();
        Box::new(move |$($args),+| fake.call($name, &($($args),+), &fake.fixtures.$field))
    }};
}

impl FakeImportList {
    pub fn new(line: OwedAnswers, fixtures: FakeImportListFixtures) -> Rc<Self> {
        Rc::new(Self { line, fixtures, progress: RefCell::default() })
    }

    pub fn handle(self: &Rc<Self>) -> ImportListHandle {
        let list = self.clone();
        let summary = self.clone();
        let filters = self.clone();
        let selection = self.clone();
        let progress = self.clone();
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
            view_change: command!(self, change, "view_change", (before, after, keys)),
            reveal_candidate: command!(self, reveal, "reveal_candidate", (request, key)),
            candidate_position: command!(self, position, "candidate_position", (request, key)),
            first_identifying_candidate: command!(
                self, identifying, "first_identifying_candidate", order => order
            ),
            keys: command!(self, keys, "keys", request => request),
            keys_between: command!(self, range, "keys_between", (request, from, to)),
            selection_source_folders: command!(
                self,
                folders,
                "selection_source_folders",
                (request, keys)
            ),
            combine_selection: command!(self, combine, "combine_selection", (request, keys)),
            separate_selection: command!(self, separate, "separate_selection", (request, keys)),
            selection_action_progress: Box::new(move |report, cx| {
                let source = FakeStream::new(&progress.line, "selection_action_progress");
                progress.progress.replace(Arc::downgrade(&source));
                LatestStream::bulk_action_progress(
                    source,
                    Arc::new(RecordingBugReporter::default()),
                    move |error, cx| report(error, cx),
                    cx,
                )
            }),
            run_selection_action: command!(
                self,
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
        let answer = first(answers, name, key);
        let arguments = format!("{key:?}");
        let line = self.line.clone();
        Box::pin(async move { line.call(name, &arguments, || answer).await })
    }

    fn selection(self: &Rc<Self>) -> ImportSelectionQuery {
        let source = PullQueue::new(&self.line, "subscribe_selection");
        let answer = source.clone();
        let fake = self.clone();
        ImportSelectionQuery {
            set_selected: Box::new(move |selected| {
                fake.line.record(&RecordedCall::new(
                    "import_selection.set_selected",
                    &format!("{selected:?}"),
                ))?;
                answer.expect_answer();
                answer.owe(first(&fake.fixtures.selection, "subscribe_selection", &selected));
                Ok(())
            }),
            values: PulledValues::map(source, std::convert::identity),
        }
    }

    fn queries(&self, request: BridgeImportListRequest) -> ImportListQueries {
        let page = first(&self.fixtures.pages, "subscribe_list_view", &request);
        let rows = page
            .as_ref()
            .map(|page| Arc::<[BridgeImportListItem]>::from(page.rows.clone()))
            .map_err(Clone::clone);
        let count = page.map(|page| LibraryListCount {
            rows: page.count.rows as usize,
            items: page.count.rows as usize,
            extra: page.count,
        });
        let view_line = self.line.clone();
        let count_line = self.line.clone();
        let arguments = format!("{request:?}");
        let count_args = arguments.clone();
        ImportListQueries {
            view: Box::new(move |first, last| {
                let source = PullQueue::with_arguments(
                    &view_line,
                    "subscribe_list_view",
                    &format!("{arguments}, {first}, {last}"),
                );
                let window = source.clone();
                let rows = rows.clone();
                let deliver = move |first: u64, last: u64| {
                    window.owe(rows.as_ref().map_err(Clone::clone).map(|rows| {
                        let start = (first as usize).min(rows.len());
                        let end = (last as usize).saturating_add(1).min(rows.len());
                        ListViewDelivery { start, rows: rows[start..end].to_vec() }
                    }));
                };
                deliver(first, last);
                let line = view_line.clone();
                Ok(ListViewQuery {
                    set_visible: Box::new(move |first, last| {
                        line.record_infallible_with(
                            "import_list_view.set_visible",
                            &format!("{first}, {last}"),
                        );
                        deliver(first, last);
                    }),
                    values: PulledValues::map(source, std::convert::identity),
                })
            }),
            count: Box::new(move || {
                let source =
                    PullQueue::with_arguments(&count_line, "subscribe_list_count", &count_args);
                source.owe(count.clone());
                Ok(PulledValues::map(source, std::convert::identity))
            }),
            sections: None,
        }
    }
}

fn first<K: PartialEq + std::fmt::Debug, V: Clone>(
    answers: &FakeAnswers<K, V>,
    name: &str,
    key: &K,
) -> Result<V, BridgeError> {
    first_of(answers.get(name, key)?, name)
}

pub(super) fn first_of<V>(
    answers: Vec<Result<V, BridgeError>>,
    name: &str,
) -> Result<V, BridgeError> {
    answers.into_iter().next().ok_or_else(|| {
        BridgeError::internal(format!("The test supplied an empty answer sequence for {name}"))
    })?
}
