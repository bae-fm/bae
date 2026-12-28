use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeError, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::WorkPageReader;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeWorkReads, OwedAnswers, RecordedCall};
use bae_gpui_test_support::{logged, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct Page {
    reads: FakeWorkReads,
    reader: Entity<WorkPageReader>,
    settling: Settling,
    count: UnansweredCount,
    deliveries: Rc<Cell<usize>>,
    counter: ViewWorkCounter,
    line: OwedAnswers,
    reporter: Arc<RecordingBugReporter>,
    _observer: gpui::Subscription,
}

impl Page {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, counter) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let count = UnansweredCount::default();
        let reads = FakeWorkReads::new(line.clone());
        let reporter = Arc::new(RecordingBugReporter::default());
        let bugs = BugReports::new(reporter.clone());
        let reader = cx.new(|_| {
            let strings = Rc::new(Strings::new(
                LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            ));
            WorkPageReader::new(count.clone(), strings, bugs, |error| {
                panic!("Work read cancellation failed: {error}")
            })
        });
        let deliveries = Rc::new(Cell::new(0));
        let seen = deliveries.clone();
        let observer = cx.update(|cx| cx.observe(&reader, move |_, _| seen.set(seen.get() + 1)));
        Self {
            reads,
            reader,
            settling,
            count,
            deliveries,
            counter,
            line,
            reporter,
            _observer: observer,
        }
    }

    fn show(&self, id: &str, cx: &mut TestAppContext) {
        self.reader.update(cx, |reader, cx| reader.show(&self.reads, id.into(), cx));
    }

    fn wait(&self, cx: &mut TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        WorkBudget::discrete("Read a work without a window")
            .allow_draws(0, "The work reader has no window")
            .check(&self.counter.take())
            .unwrap();
    }

    fn shown(&self, cx: &mut TestAppContext) -> Option<String> {
        self.reader.read_with(cx, |reader, _| {
            reader.state().answer().flatten().map(|page| page.work.work_id.clone())
        })
    }
}

#[gpui::test]
fn switching_works_drops_the_old_page(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    page.reads.answer("work-1");
    page.wait(cx);
    assert_eq!(page.shown(cx).as_deref(), Some("work-1"));

    page.show("work-2", cx);
    assert_eq!(page.shown(cx), None);
    let before = page.deliveries.get();
    page.reads.answer_except_tracks("work-2");
    page.reads.answer_tracks("work-1", Some(Vec::new()));
    page.reads.answer_tracks("work-2", Some(Vec::new()));
    page.wait(cx);
    assert_eq!(page.shown(cx).as_deref(), Some("work-2"));
    assert_eq!(page.deliveries.get() - before, 1);

    let calls = page.line.calls();
    for read in ["head", "parts", "releases", "tracks", "sections"] {
        let open = format!("subscribe_work_{read}");
        assert_eq!(page.line.call_count(&open), 1);
        let retarget = RecordedCall::new(&format!("{open}.set_id"), "work-2");
        assert_eq!(calls.iter().filter(|call| **call == retarget).count(), 1);
    }
}

#[gpui::test]
fn a_failure_shows_the_answered_page(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    page.reads.answer_except_tracks("work-1");
    page.reads.fail_parts(BridgeError::internal("Work parts failed"));
    // `page.wait` ends when each read has answered, and the tracks' read has not.
    page.line.drawn_at_each_answer(|| cx.run_until_parked());
    page.reader.read_with(cx, |reader, _| assert!(reader.state().error().is_some()));
    page.reads.answer_tracks("work-1", Some(Vec::new()));
    page.wait(cx);
    assert_eq!(page.shown(cx).as_deref(), Some("work-1"));
    page.reader.read_with(cx, |reader, _| assert!(reader.state().error().is_some()));
}

#[gpui::test]
fn a_dependent_read_with_no_value_is_reported(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    page.reads.answer_except_tracks("work-1");
    page.reads.answer_tracks("work-1", None);
    let (_, events) = logged(|| page.wait(cx));
    assert!(events.iter().any(|event| event.contains("dependent read")), "{events:?}");
    page.reader.read_with(cx, |reader, _| assert!(reader.state().error().is_some()));
    assert_eq!(
        page.reporter.reports(),
        [("Read a work's page".into(), "A dependent read returned no value for a work".into())]
    );
}

#[gpui::test]
fn reopening_shows_the_last_answers(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    page.reads.answer("work-1");
    page.wait(cx);

    page.reader.update(cx, |reader, _| reader.close());
    page.wait(cx);
    assert!(page.line.snapshot().open_reads.is_empty());
    let before = page.deliveries.get();
    page.show("work-1", cx);
    assert_eq!(page.shown(cx).as_deref(), Some("work-1"));
    assert_eq!(page.deliveries.get(), before);
    page.reads.answer("work-1");
    page.wait(cx);
    assert_eq!(page.deliveries.get(), before);
}

#[gpui::test]
fn reopening_forgets_the_failure(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    page.reads.answer_except_tracks("work-1");
    page.reads.fail_parts(BridgeError::internal("Work parts failed"));
    page.reads.answer_tracks("work-1", Some(Vec::new()));
    page.wait(cx);

    page.reader.update(cx, |reader, _| reader.close());
    page.wait(cx);
    page.show("work-1", cx);
    page.reader.read_with(cx, |reader, _| assert_eq!(reader.state().error(), None));
    page.reads.answer("work-1");
    page.wait(cx);
}

#[gpui::test]
fn first_show_changes_nothing(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    page.show("work-1", cx);
    assert_eq!(page.deliveries.get(), 0);
    assert_eq!(page.shown(cx), None);
}
