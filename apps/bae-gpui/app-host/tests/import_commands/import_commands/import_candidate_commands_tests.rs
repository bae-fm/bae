use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    path::PathBuf,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeCandidateActionGroup, BridgeError, BridgeErrorCategory,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportList, FakeImportListFixtures, FakeImporter, OwedAnswers};
use bae_gpui_import_window::ImportCandidateCommands;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    commit_fields::{CommitFields, FieldNotStored, SendFieldTexts},
    import_candidate_action_offer::ImportCandidateActionOffer,
    import_selection::ImportSelection,
    importer::ImporterWrites,
    serial_commands::CommitRequest,
    ui_store::UiStore,
};
use bae_gpui_test_support::{panicking_bug_reports, Settling};
use futures_util::FutureExt;
use gpui::{App, AppContext, Empty, Entity, TestAppContext, Window, WindowHandle};

use super::{commands_sent, commit_fields};
use crate::{import_fixtures::request, test_strings::english};

const FIRST: &[u8] = b"/music/first";
const SECOND: &[u8] = b"/music/second";

/// The import screen's commands over a shown import list.
struct Screen {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    selection: Entity<ImportSelection>,
    importer: Arc<FakeImporter>,
    /// The window's alert, which a command's failure shows in.
    alert: Entity<AppErrorAlert>,
    commands: ImportCandidateCommands<FakeImporter>,
    revealed: Rc<RefCell<Vec<PathBuf>>>,
    window: WindowHandle<Empty>,
}

impl Screen {
    fn new(fixtures: FakeImportListFixtures, cx: &mut TestAppContext) -> Self {
        Self::committing(fixtures, Ok(()), cx)
    }

    /// A screen whose commit of the focused field answers `stored`.
    fn committing(
        fixtures: FakeImportListFixtures,
        stored: Result<(), FieldNotStored>,
        cx: &mut TestAppContext,
    ) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let fake = FakeImportList::new(line.clone(), fixtures);
        let strings = cx.update(|cx| english().into_entity(cx));
        let selection = cx.new(|_| {
            ImportSelection::new(
                fake.calls(),
                count.clone(),
                Rc::new(|error, _| panic!("{error}")),
                strings.clone(),
                Rc::new(|error, _| panic!("{error:?}")),
                |error| panic!("{error}"),
                panicking_bug_reports(),
            )
        });
        selection.update(cx, |selection, _| selection.show_request(request()));
        let importer: Arc<FakeImporter> = FakeImporter::new(line.clone());
        importer.source_folders.lock().unwrap().set(FIRST.to_vec(), vec![Ok(vec![FIRST.to_vec()])]);
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
        let revealed: Rc<RefCell<Vec<PathBuf>>> = Rc::default();
        let show = revealed.clone();
        let send_texts = send_one_text(commit_fields(&line, stored));
        let commands = ImportCandidateCommands::new(
            importer.clone(),
            selection.clone(),
            ui,
            strings,
            send_texts,
            ImporterWrites::default(),
            Rc::new(move |folder, _| show.borrow_mut().push(folder.to_owned())),
            count.clone(),
        );
        let window = cx.add_window(|_, _| Empty);
        alert.update(cx, |alert, cx| alert.place_pending(window.window_id(), cx));
        Self { line, count, settling, selection, importer, alert, commands, revealed, window }
    }

    fn run<V>(
        &mut self,
        cx: &mut TestAppContext,
        command: impl FnOnce(&mut ImportCandidateCommands<FakeImporter>, &mut Window, &mut App) -> V,
    ) -> V {
        let commands = &mut self.commands;
        self.window.update(cx, |_, window, cx| command(commands, window, cx)).unwrap()
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }
}

/// The fields of a form where the one with the focus has one text to send, which `commit` sends:
/// a later ask finds no field that waits on a write.
fn send_one_text(commit: CommitFields) -> SendFieldTexts {
    let sent = Cell::new(false);
    Rc::new(move |cx| {
        let request = CommitRequest::for_texts();
        if !sent.replace(true) {
            request.add(commit(cx).shared());
        }
        request
    })
}

/// A row's offer of `action`. The group a menu lists it in changes nothing about running it.
fn row_offer(action: BridgeCandidateAction, key: &[u8]) -> ImportCandidateActionOffer {
    let group = BridgeCandidateActionGroup::Importing;
    let row_key = Some(key.to_vec());
    ImportCandidateActionOffer { action, applicable: 1, enabled: true, group, row_key }
}

fn runs(action: BridgeCandidateAction, key: &[u8]) -> FakeImportListFixtures {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.action.set((request(), action, vec![key.to_vec()]), vec![Ok(Vec::new())]);
    fixtures
}

#[gpui::test]
fn two_rows_asked_for_at_once_keep_one_run(cx: &mut TestAppContext) {
    let skip = BridgeCandidateAction::Skip;
    let mut test = Screen::new(runs(skip, FIRST), cx);

    let asked = test.run(cx, |commands, window, cx| {
        let first = commands.request(row_offer(skip, FIRST), window, cx);
        let second = commands.request(row_offer(skip, SECOND), window, cx);
        [first, second]
    });
    test.settle(cx);

    assert_eq!(asked, [None, None]);
    assert_eq!(commands_sent(&test.line), ["end_editing", "run_selection_action"]);
    test.selection.read_with(cx, |selection, _| {
        assert_eq!(selection.keys(), &BTreeSet::from([FIRST.to_vec()]));
    });
}

#[gpui::test]
fn a_question_sends_no_call_until_its_answer(cx: &mut TestAppContext) {
    let clear = BridgeCandidateAction::ClearMetadata;
    let mut test = Screen::new(runs(clear, FIRST), cx);
    let offer = row_offer(clear, FIRST);

    let question = test.run(cx, |commands, window, cx| commands.request(offer.clone(), window, cx));
    test.settle(cx);

    assert_eq!(question, Some(offer.clone()));
    assert!(commands_sent(&test.line).is_empty());
    test.selection.read_with(cx, |selection, _| assert!(selection.keys().is_empty()));

    test.run(cx, |commands, window, cx| commands.perform(offer, window, cx));
    test.settle(cx);

    assert_eq!(commands_sent(&test.line), ["end_editing", "run_selection_action"]);
}

#[gpui::test]
fn a_row_reveals_its_folders(cx: &mut TestAppContext) {
    let mut test = Screen::new(FakeImportListFixtures::default(), cx);

    test.run(cx, |commands, window, cx| {
        commands.reveal_candidate_sources(FIRST.to_vec(), window, cx)
    });
    test.settle(cx);

    assert_eq!(*test.revealed.borrow(), [PathBuf::from("/music/first")]);
}

#[gpui::test]
fn leaving_the_view_ends_a_reveal_and_no_write(cx: &mut TestAppContext) {
    let mut test = Screen::new(FakeImportListFixtures::default(), cx);
    test.line.hold("end_editing");
    test.line.hold("candidate_source_folders");
    test.run(cx, |commands, window, cx| {
        commands.reveal_candidate_sources(FIRST.to_vec(), window, cx);
        commands.start_import(SECOND.to_vec(), window, cx);
    });
    cx.run_until_parked();

    let Screen { line, count, settling, commands, revealed, .. } = test;
    drop(commands);
    line.release("end_editing");
    line.release("candidate_source_folders");
    settling.wait(cx, |_| count.value()).unwrap();

    assert!(commands_sent(&line).contains(&"start_import".to_string()));
    assert!(revealed.borrow().is_empty());
}

#[gpui::test]
fn an_import_whose_field_is_not_stored_sends_nothing(cx: &mut TestAppContext) {
    let mut test = Screen::committing(Default::default(), Err(FieldNotStored), cx);

    test.run(cx, |commands, window, cx| commands.start_import(FIRST.to_vec(), window, cx));
    test.settle(cx);

    assert_eq!(commands_sent(&test.line), ["end_editing"]);
}

#[gpui::test]
fn a_selection_action_whose_field_is_not_stored_sends_nothing(cx: &mut TestAppContext) {
    let skip = BridgeCandidateAction::Skip;
    let mut test = Screen::committing(runs(skip, FIRST), Err(FieldNotStored), cx);

    let question =
        test.run(cx, |commands, window, cx| commands.request(row_offer(skip, FIRST), window, cx));
    test.settle(cx);

    assert_eq!(question, None);
    assert_eq!(commands_sent(&test.line), ["end_editing"]);
    test.selection.read_with(cx, |selection, _| assert!(!selection.is_running()));
}

/// *Cancel all* of the imports asks core, and says why where core could not cancel them.
#[gpui::test]
fn a_refused_cancel_of_every_import_is_told(cx: &mut TestAppContext) {
    let mut test = Screen::new(FakeImportListFixtures::default(), cx);
    let refusal =
        BridgeError::diagnostic(BridgeErrorCategory::Database, "The cancel could not be written");
    test.importer.failures.lock().unwrap().push_back(refusal);

    test.run(cx, |commands, window, cx| commands.cancel_all_imports(window, cx));
    test.settle(cx);

    assert_eq!(commands_sent(&test.line), ["cancel_all_imports"]);
    let shown = test.alert.read_with(cx, |alert, _| {
        alert.shown_error(test.window.window_id()).and_then(|error| error.detail.clone())
    });
    assert_eq!(shown.as_deref(), Some("The cancel could not be written"));
}
