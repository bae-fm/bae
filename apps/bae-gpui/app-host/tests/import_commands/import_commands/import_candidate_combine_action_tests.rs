use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeError, RecordingBugReporter};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportList, FakeImportListFixtures, OwedAnswers};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    held_requests::RequestListener,
    import_candidate_combine_action::ImportCandidateCombineAction,
    import_selection::ImportSelection,
    ui_store::{MainSection, UiStore},
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, Task, TestAppContext};

use super::commands_sent;
use crate::{import_fixtures::request, test_strings::english};

const COMBINED: &[u8] = b"grouping-new";

/// The keys a listening list has received, with the listener that receives them.
type Reveals = (Rc<RefCell<Vec<Vec<u8>>>>, RequestListener<Vec<u8>>);

/// Two selected folders, whose combination core answers with `combined`.
struct Combine {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
    errors: Rc<RefCell<Vec<BridgeError>>>,
}

impl Combine {
    fn new(combined: Result<Vec<u8>, BridgeError>, cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let parts = [b"/music/a".to_vec(), b"/music/b".to_vec()];
        let mut fixtures = FakeImportListFixtures::default();
        fixtures.combine.set((request(), parts.to_vec()), vec![combined]);
        let fake = FakeImportList::new(line.clone(), fixtures);
        let errors: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let report = errors.clone();
        let strings = cx.update(|cx| english().into_entity(cx));
        let selection = cx.new(|_| {
            ImportSelection::new(
                fake.calls(),
                count.clone(),
                Rc::new(move |error, _| report.borrow_mut().push(error)),
                strings,
                Rc::new(|error, _| panic!("{error:?}")),
                |error| panic!("{error}"),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
            )
        });
        selection.update(cx, |selection, cx| {
            selection.show_request(request());
            selection.select_only(parts.into_iter().collect(), cx);
        });
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        Self { line, count, settling, selection, ui, errors }
    }

    fn switch_to_import(&self, cx: &mut TestAppContext) {
        self.ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
    }

    fn run(&self, cx: &mut TestAppContext) {
        cx.update(|cx| {
            ImportCandidateCombineAction::run(&self.selection, &self.ui, Task::ready(Ok(())), cx)
        });
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        assert_eq!(commands_sent(&self.line), ["combine_selection"]);
    }

    /// The reveals a list that starts listening now receives.
    fn reveals(&self, cx: &mut TestAppContext) -> Reveals {
        let received: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let receive = received.clone();
        let listener = self.ui.update(cx, |ui, cx| {
            ui.import_candidate_reveals()
                .listen(move |key, _| receive.borrow_mut().push(key.clone()), cx)
        });
        cx.run_until_parked();
        (received, listener)
    }
}

#[gpui::test]
fn combines_the_selection_and_reveals_the_release(cx: &mut TestAppContext) {
    let test = Combine::new(Ok(COMBINED.to_vec()), cx);
    test.switch_to_import(cx);

    test.run(cx);

    let (received, _listener) = test.reveals(cx);
    assert_eq!(*received.borrow(), [COMBINED.to_vec()]);
    assert!(test.errors.borrow().is_empty());
}

#[gpui::test]
fn leaving_import_reveals_nothing(cx: &mut TestAppContext) {
    let test = Combine::new(Ok(COMBINED.to_vec()), cx);

    test.run(cx);

    let (received, _listener) = test.reveals(cx);
    assert!(received.borrow().is_empty());
    test.ui.read_with(cx, |ui, _| assert_eq!(ui.active_section(), MainSection::Library));
    assert!(test.errors.borrow().is_empty());
}

#[gpui::test]
fn failure_reveals_nothing(cx: &mut TestAppContext) {
    let test = Combine::new(Err(BridgeError::internal("Combine refused")), cx);
    test.switch_to_import(cx);

    test.run(cx);

    // Nothing waits for the list: the first request a listener gets is one sent after it began
    // to listen.
    let (received, _listener) = test.reveals(cx);
    test.ui.update(cx, |ui, cx| ui.navigate_to_import_candidate(b"later".to_vec(), cx));
    cx.run_until_parked();
    assert_eq!(*received.borrow(), [b"later".to_vec()]);
    assert_eq!(test.errors.borrow().len(), 1);
}
