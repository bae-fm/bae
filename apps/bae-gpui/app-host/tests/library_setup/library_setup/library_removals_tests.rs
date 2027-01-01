use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeBeforeRemoval, BridgeClosingProgress, BridgeClosingStep,
    BridgeError, BridgeErrorCategory, BridgeLibrary, BridgeLibraryRemoval, BridgeLibraryState,
    BridgeReplacedBy, BridgeSetupStep, BridgeStorageLocation, BridgeUnfinishedRemoval,
    RecordingBugReporter, SetupLine,
};
use bae_gpui_bae_kit_services::{HostWiring, LibraryRemovalProgress, LibraryRemovals, RemovalLoss};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, RecordedCall};
use bae_gpui_services::library_removal_confirmation::{LibraryRemovalConfirmation, RemovalEnding};
use bae_gpui_test_support::{for_each_case, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

use crate::test_strings::english;

fn deleting_files() -> BridgeClosingProgress {
    BridgeClosingProgress {
        step: BridgeClosingStep::DeletingFiles,
        key: "core.library.closing_step.deleting_files".into(),
        fraction: None,
    }
}

/// What core finds before a removal while no other computer fails to answer.
fn before(holds_unsent: bool) -> BridgeBeforeRemoval {
    BridgeBeforeRemoval { holds_unsent, computer_away: None }
}

struct RemovalTest {
    host: Arc<FakeBridgeHost>,
    model: Entity<LibraryRemovals<FakeBridgeHost>>,
    settling: Settling,
    unanswered: UnansweredCount,
    work: ViewWorkCounter,
}

impl RemovalTest {
    fn new(cx: &mut TestAppContext, state: BridgeLibraryState) -> Self {
        let mut library = FakeLibrary::new("library-1");
        library.library.state = state;
        library.closing_steps = vec![deleting_files()];
        let host = Arc::new(FakeBridgeHost::with_library(library));
        let unanswered = UnansweredCount::default();
        let (settling, work) = cx
            .update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
        let wiring = HostWiring::new(
            host.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            unanswered.clone(),
        );
        let model = cx.new(|_| LibraryRemovals::new(wiring, |_| {}));
        Self { host, model, settling, unanswered, work }
    }

    fn ask(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| model.ask(self.host.libraries[0].library.clone(), cx));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.unanswered.value(), 0);
        WorkBudget::discrete("Remove a library")
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn calls(&self) -> Vec<RecordedCall> {
        self.host
            .line
            .calls()
            .into_iter()
            .filter(|call| {
                matches!(
                    call.name.as_str(),
                    "before_removal"
                        | "open_library"
                        | "remove_library"
                        | "remove_unopenable_library"
                        | "finish_deletion"
                        | "finish_removals"
                        | "close_library"
                )
            })
            .collect()
    }
}

#[gpui::test]
fn failed_count_asks_again(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.host.removals.answer_before(Err(BridgeError::config("Count failed")));
    test.host.removals.answer_before(Ok(before(true)));

    test.ask(cx);
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert!(model.confirmation().is_none());
        assert_eq!(model.failure().unwrap().library.id, "library-1");
        assert!(model.leftover().is_none());
    });
    test.model.update(cx, |model, cx| model.retry(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.confirmation().unwrap().loss, RemovalLoss::Counted(before(true)));
        assert!(model.failure().is_none());
    });
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settle(cx);

    assert_eq!(
        test.calls(),
        [
            RecordedCall::new("before_removal", "library-1"),
            RecordedCall::new("before_removal", "library-1"),
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("remove_library", "library-1"),
        ]
    );
}

#[gpui::test]
fn an_earlier_read_keeps_the_newer_progress(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.host.removals.answer_before(Ok(before(false)));
    test.host.line.hold("before_removal");
    test.ask(cx);
    test.settling.wait(cx, |_| 0).unwrap();

    test.ask(cx);
    test.settling.wait(cx, |_| 0).unwrap();

    // Asking again stops the first count, and the progress is the second's until it ends.
    test.model.read_with(cx, |model, _| assert!(model.progress().is_some()));
    test.host.line.release("before_removal");
    assert!(test.host.line.hand_on_next(), "the second count answers");
    test.settle(cx);
    assert!(!test.host.line.hand_on_next(), "the first count has nothing to answer");
    test.model.read_with(cx, |model, _| {
        assert!(model.progress().is_none());
        assert!(model.confirmation().is_some());
    });
}

#[gpui::test]
fn failed_removal_keeps_what_was_confirmed(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::NameUnreadable);
    test.host.removals.answer_removal(Err(BridgeError::config("Removal failed")));
    test.host.removals.answer_removal(Err(BridgeError::config("Removal failed again")));
    test.ask(cx);
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        let failed = model.failure().unwrap();
        assert_eq!(failed.library.id, "library-1");
        assert_eq!(failed.confirmed_loss(), Some(RemovalLoss::Uncounted));
        assert!(model.confirmation().is_none());
        assert!(model.leftover().is_none());
        assert!(model.progress().is_none());
    });

    test.model.update(cx, |model, cx| model.retry(cx));
    test.settle(cx);

    assert_eq!(
        test.calls(),
        [
            RecordedCall::new("remove_unopenable_library", "library-1"),
            RecordedCall::new("remove_unopenable_library", "library-1"),
        ]
    );
    test.model.read_with(cx, |model, _| assert!(model.failure().is_some()));

    test.model.update(cx, |model, cx| model.dismiss(cx));
    test.model.read_with(cx, |model, _| assert!(model.failure().is_none()));
}

fn deletion_unfinished() -> BridgeLibraryState {
    BridgeLibraryState::DeletionUnfinished { line_key: "core.error.deletion_unfinished".into() }
}

fn unreadable() -> BridgeLibraryState {
    BridgeLibraryState::Unreadable { error: BridgeError::config("settings") }
}

fn replacement_unfinished() -> BridgeLibraryState {
    BridgeLibraryState::ReplacementUnfinished {
        by: BridgeReplacedBy::Restore,
        line_key: "core.error.replacement_unfinished.restore".into(),
    }
}

fn library(state: BridgeLibraryState) -> BridgeLibrary {
    let mut library = FakeLibrary::new("library-1").library.clone();
    library.state = state;
    library
}

fn unfinished(
    category: BridgeErrorCategory,
    files_remain: bool,
    can_retry: bool,
) -> BridgeUnfinishedRemoval {
    BridgeUnfinishedRemoval {
        error: BridgeError::diagnostic(category, "The removal stopped"),
        files_remain,
        can_retry,
    }
}

/// A removal that left files another try can delete.
fn files_remaining() -> BridgeUnfinishedRemoval {
    unfinished(BridgeErrorCategory::Network, true, true)
}

#[gpui::test]
fn reading_loses_nothing(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.host.removals.answer_before(Ok(before(true)));
    test.ask(cx);
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.confirmation().unwrap().loss, RemovalLoss::Counted(before(true)));
        assert!(model.failure().is_none());
    });
    assert_eq!(test.calls(), [RecordedCall::new("before_removal", "library-1")]);
}

fn unopenable_is_uncounted(state: BridgeLibraryState, cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.model.update(cx, |model, cx| model.ask(library(state), cx));
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.confirmation().unwrap().loss, RemovalLoss::Uncounted);
        assert!(model.failure().is_none());
    });
    test.settle(cx);
    assert_eq!(test.calls(), []);
}

for_each_case!(gpui unopenable_is_uncounted:
    an_unreadable_library => unreadable(),
    an_unfinished_replacement => replacement_unfinished(),
    an_unfinished_deletion => deletion_unfinished(),
);

#[gpui::test]
fn confirmed_removal_removes(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.ask(cx);
    test.settle(cx);
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settle(cx);
    assert_eq!(
        test.calls(),
        [
            RecordedCall::new("before_removal", "library-1"),
            RecordedCall::new("open_library", "library-1, false"),
            RecordedCall::new("remove_library", "library-1"),
        ]
    );
    test.model.read_with(cx, |model, _| {
        assert!(model.failure().is_none());
        assert!(model.leftover().is_none());
        assert!(model.progress().is_none());
    });
}

#[gpui::test]
fn finishing_removes_without_opening(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, deletion_unfinished());
    test.model.update(cx, |model, cx| model.finish_deletion(library(deletion_unfinished()), cx));
    test.settle(cx);
    assert_eq!(test.calls(), [RecordedCall::new("finish_deletion", "library-1")]);
    test.model.read_with(cx, |model, _| {
        assert!(model.failure().is_none());
        assert!(model.leftover().is_none());
        assert!(model.progress().is_none());
    });
}

#[gpui::test]
fn confirmed_uncounted_removes_without_opening(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::NameUnreadable);
    test.ask(cx);
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settle(cx);
    assert_eq!(test.calls(), [RecordedCall::new("remove_unopenable_library", "library-1")]);
    test.model.read_with(cx, |model, _| {
        assert!(model.failure().is_none());
        assert!(model.leftover().is_none());
        assert!(model.progress().is_none());
    });
}

#[gpui::test]
fn leftover_files_are_not_a_failure(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.host
        .removals
        .answer_removal(Ok(BridgeLibraryRemoval::Unfinished { removal: files_remaining() }));
    test.ask(cx);
    test.settle(cx);
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert!(model.failure().is_none());
        assert!(model.leftover().unwrap().files_remain);
    });
}

#[gpui::test]
fn uncounted_removal_writes_its_steps(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::NameUnreadable);
    test.host.line.hold("remove_unopenable_library");
    test.ask(cx);
    test.model.update(cx, |model, cx| model.confirm(cx));
    test.settling.wait(cx, |_| 0).unwrap();
    test.model.read_with(cx, |model, _| {
        let Some(LibraryRemovalProgress::Removing { library, opening, closing }) = model.progress()
        else {
            panic!("The removal is running");
        };
        assert_eq!(library.id, "library-1");
        assert!(opening.is_none());
        let (step, _following) = closing.steps().follow(|_, _| {});
        assert_eq!(step, Some(deleting_files()));
    });
    assert!(test.host.line.call_count("feed_closing_steps") > 0);
    test.host.line.release("remove_unopenable_library");
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert!(model.progress().is_none());
        assert!(model.failure().is_none());
        assert!(model.leftover().is_none());
    });
}

#[gpui::test]
fn ending() {
    let synced = library(BridgeLibraryState::Openable {
        storage: Some(BridgeStorageLocation::S3 {
            bucket: "music-library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
    });
    assert_eq!(RemovalEnding::of(&synced), RemovalEnding::Remove);
    let local = library(BridgeLibraryState::Openable { storage: None });
    assert_eq!(RemovalEnding::of(&local), RemovalEnding::Delete);
}

fn unopenable_ending(state: BridgeLibraryState) {
    assert_eq!(RemovalEnding::of(&library(state)), RemovalEnding::Remove);
}

for_each_case!(unopenable_ending:
    an_unreadable_library => unreadable(),
    an_unfinished_replacement => replacement_unfinished(),
    an_unfinished_deletion => deletion_unfinished(),
);

#[gpui::test]
fn warns_of_unsent() {
    let synced = library(BridgeLibraryState::Openable { storage: None });
    let warns = |loss| LibraryRemovalConfirmation::warns_of_unsent(&synced, &loss);
    assert!(warns(RemovalLoss::Counted(before(true))));
    assert!(!warns(RemovalLoss::Counted(before(false))));
    assert!(!warns(RemovalLoss::Uncounted));
}

#[gpui::test]
fn counted_loss() {
    let local = library(BridgeLibraryState::Openable { storage: None });
    assert_eq!(
        LibraryRemovalConfirmation::message(
            &local,
            &RemovalLoss::Counted(before(true)),
            &english()
        ),
        "You have not synced this library. bae will delete it for good. Your audio files stay in \
         their folders."
    );
}

fn uncounted_loss(state: BridgeLibraryState) {
    assert_eq!(
        LibraryRemovalConfirmation::message(&library(state), &RemovalLoss::Uncounted, &english()),
        "bae cannot open this library, so you will lose any changes on this computer that it has \
         not sent. bae deletes the copy on this computer. A library kept in the cloud stays there."
    );
}

for_each_case!(uncounted_loss:
    an_unreadable_library => unreadable(),
    an_unfinished_replacement => replacement_unfinished(),
    an_unfinished_deletion => deletion_unfinished(),
);

#[gpui::test]
fn retry_finishes_an_earlier_removal(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.host
        .removals
        .answer_finishing(BridgeLibraryRemoval::Unfinished { removal: files_remaining() });
    test.model.update(cx, |model, _| model.record_unfinished(Some(files_remaining())));
    test.model.update(cx, |model, cx| model.finish_files(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| assert!(model.leftover().unwrap().files_remain));
    test.host.line.hold("finish_removals");
    test.model.update(cx, |model, cx| model.finish_files(cx));
    test.settling.wait(cx, |_| 0).unwrap();
    test.model.read_with(cx, |model, _| {
        let Some(LibraryRemovalProgress::FinishingFiles(steps)) = model.progress() else {
            panic!("The files are being finished");
        };
        let (step, _following) = steps.steps().follow(|_, _| {});
        let Some(SetupLine::Step(step)) = step else {
            panic!("The finishing writes its step");
        };
        assert_eq!(step.step, BridgeSetupStep::FinishingRemovals);
    });
    test.host.line.release("finish_removals");
    test.settle(cx);
    test.model.read_with(cx, |model, _| {
        assert!(model.progress().is_none());
        assert!(model.leftover().is_none());
    });
    assert_eq!(
        test.calls(),
        [RecordedCall::new("finish_removals", ""), RecordedCall::new("finish_removals", "")]
    );
}

#[gpui::test]
fn stopped_before_the_delete(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.model.update(cx, |model, _| {
        model.record_unfinished(Some(unfinished(BridgeErrorCategory::Network, false, false)))
    });
    test.model.update(cx, |model, cx| model.finish_files(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| assert!(!model.leftover().unwrap().files_remain));
    assert_eq!(test.calls(), []);
}

#[gpui::test]
fn files_no_retry_can_delete(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    let removal = unfinished(BridgeErrorCategory::Database, true, false);
    test.model.update(cx, |model, _| model.record_unfinished(Some(removal)));
    test.model.update(cx, |model, cx| model.finish_files(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| assert!(model.leftover().unwrap().files_remain));
    assert_eq!(test.calls(), []);
}

#[gpui::test]
fn nothing_left(cx: &mut TestAppContext) {
    let test = RemovalTest::new(cx, BridgeLibraryState::Openable { storage: None });
    test.model.update(cx, |model, _| model.record_unfinished(None));
    test.model.update(cx, |model, cx| model.finish_files(cx));
    test.settle(cx);
    test.model.read_with(cx, |model, _| assert!(model.leftover().is_none()));
    assert_eq!(test.calls(), []);
}

/// A library that Ana's Mac keeps.
fn kept_on() -> BridgeLibrary {
    let computer = Some("Ana’s Mac".into());
    let storage = Some(BridgeStorageLocation::OwnComputer { computer });
    library(BridgeLibraryState::Openable { storage })
}

fn a_library_on_another_computer_stays_there(holds_unsent: bool) {
    let library = kept_on();
    assert_eq!(RemovalEnding::of(&library), RemovalEnding::Remove);
    let loss = RemovalLoss::Counted(before(holds_unsent));
    assert_eq!(
        LibraryRemovalConfirmation::message(&library, &loss, &english()),
        "The library will remain on Ana’s Mac and on your other devices."
    );
    let computer_away = Some("Ana’s Mac".into());
    let away = RemovalLoss::Counted(BridgeBeforeRemoval { holds_unsent, computer_away });
    assert_eq!(
        LibraryRemovalConfirmation::message(&library, &away, &english()),
        "Ana’s Mac does not answer. bae will remove the library from this computer, which stays \
         in the library’s list of devices."
    );
    assert_eq!(LibraryRemovalConfirmation::warns_of_unsent(&library, &away), holds_unsent);
}

for_each_case!(a_library_on_another_computer_stays_there:
    with_each_change_sent => false,
    with_unsent_changes => true,
);

fn deleting_a_library_kept_here((state, loss): (BridgeLibraryState, RemovalLoss)) {
    let library = BridgeLibrary { kept_here: true, ..library(state) };
    assert_eq!(RemovalEnding::of(&library), RemovalEnding::Delete);
    assert!(!LibraryRemovalConfirmation::warns_of_unsent(&library, &loss));
    assert_eq!(
        LibraryRemovalConfirmation::message(&library, &loss, &english()),
        "Sync will end for your other devices, which keep what they have. Your audio files stay in \
         their folders. bae will delete the files other computers sent to this computer."
    );
}

for_each_case!(deleting_a_library_kept_here:
    an_openable_library => {
        let storage = Some(BridgeStorageLocation::OwnComputer { computer: None });
        (BridgeLibraryState::Openable { storage }, RemovalLoss::Counted(before(true)))
    },
    an_unreadable_library => (unreadable(), RemovalLoss::Uncounted),
    an_unfinished_replacement => (replacement_unfinished(), RemovalLoss::Uncounted),
    an_unfinished_deletion => (deletion_unfinished(), RemovalLoss::Uncounted),
);
