use std::sync::Arc;

use bae_gpui::RootView;
use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::{
    code_as_entered, BridgeBootstrapState, BridgeBootstrapStatus, BridgeError, BridgeErrorCategory,
    BridgeMessage, BridgePendingReason, BridgePendingRecord, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_components::GpuiProgressTrack;
use bae_gpui_fake_core::{code_picture, FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::settings::sync_page::new_restore_code;
use bae_gpui_fixtures::welcome_screen::{
    downloading, invite, new_computer, INVITE_CODE, PAIRING_CODE, RESTORE_CODE,
    RESTORE_CODE_WITHOUT_KEY,
};
use bae_gpui_services::scanner_camera::{CameraFailure, CameraFrame};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

const CONFIRMATION: &str = "412 778";

fn calls(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls_of(name);
    calls.iter().map(|call| format!("{call:?}")).collect()
}

fn shows(app: &mut FakeApp, text: &str) -> bool {
    app.window.painted_texts().iter().any(|(painted, _)| painted == text)
}

fn has(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

async fn welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

/// The Enter code sheet over the first screen.
async fn enter_code(host: FakeBridgeHost) -> FakeApp {
    let mut app = welcome(host).await;
    app.interaction(
        WorkBudget::discrete("Open Enter code")
            .allow_draws(3, "The sheet opens and its field takes the focus"),
        |window| window.click("welcome-enter-code"),
    );
    app
}

fn type_code(app: &mut FakeApp, code: &str) {
    app.window.type_text(code);
    app.settle().unwrap();
}

fn press(app: &mut FakeApp, id: &'static str) {
    app.interaction(
        WorkBudget::discrete(id).allow_draws(8, "A step, its sheet or its progress takes over"),
        |window| window.click(id),
    );
}

/// The join's name step, with a name typed.
async fn name_step(host: FakeBridgeHost) -> FakeApp {
    let mut app = enter_code(host).await;
    type_code(&mut app, INVITE_CODE);
    press(&mut app, "welcome-code-continue");
    type_code(&mut app, "Ines");
    app
}

fn waiting_for_approval(app: &mut FakeApp) {
    app.host.bootstrap.state(BridgeBootstrapState {
        status: BridgeBootstrapStatus::WaitingForApproval { confirmation: CONFIRMATION.into() },
        cancellable: false,
        unanswered: false,
    });
    app.settle().unwrap();
}

fn answer_with_library(app: &mut FakeApp) {
    let library = Arc::new(app.host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    app.host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
}

#[gpui::test]
async fn enter_code_shows_the_empty_sheet(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    assert!(shows(&mut app, "Enter your restore code, or an invite to a library."));
    press(&mut app, "welcome-code-continue");
    assert!(calls(&app, "decode_code_info").is_empty());
    app.finish();
}

/// The text of the code field, as a screen reader reads it.
fn code_value(app: &mut FakeApp) -> String {
    let tree = app.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let field = nodes
        .values()
        .find(|node| node["aria"]["role"] == "MultilineTextInput")
        .expect("the code field is in the tree");
    field["aria"]["value"].as_str().unwrap_or_default().to_owned()
}

#[gpui::test]
async fn typing_code_groups_it_and_turns_on_continue(_cx: &mut TestAppContext) {
    let host = new_computer();
    let refused = BridgeError::config("The fixture cannot read the code");
    host.bootstrap.code(code_as_entered("abcde".into()), Err(refused));
    let mut app = enter_code(host).await;
    app.window.activate_accessibility();
    app.interaction(
        WorkBudget::discrete("Type a code").allow_draws(10, "Each typed character draws the field"),
        |window| window.type_text("abcde"),
    );
    assert_eq!(code_value(&mut app), "abcd e");
    press(&mut app, "welcome-code-continue");
    assert_eq!(calls(&app, "decode_code_info").len(), 1);
    app.finish();
}

#[gpui::test]
async fn typing_inside_code_keeps_the_caret(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.window.activate_accessibility();
    type_code(&mut app, "abcdefgh");
    assert_eq!(code_value(&mut app), "abcd efgh");
    for _ in 0..7 {
        app.window.shortcut("left");
    }
    app.settle().unwrap();
    app.interaction(
        WorkBudget::discrete("Type inside a code").allow_draws(3, "The groups move"),
        |window| window.type_text("x"),
    );
    assert_eq!(code_value(&mut app), "abxc defg h");
    // The caret stays after the typed character, so the next one follows it.
    type_code(&mut app, "y");
    assert_eq!(code_value(&mut app), "abxy cdef gh");
    app.finish();
}

mod cancel_closes_code_entry {
    use super::*;

    #[gpui::test]
    async fn by_a_click(_cx: &mut TestAppContext) {
        let mut app = enter_code(new_computer()).await;
        app.interaction(
            WorkBudget::discrete("Close Enter code").allow_draws(3, "The focus returns"),
            |window| window.click("welcome-code-cancel"),
        );
        assert!(!has(&mut app, "welcome-code-continue"));
        assert!(has(&mut app, "welcome-enter-code"));
        app.finish();
    }

    #[gpui::test]
    async fn by_escape(_cx: &mut TestAppContext) {
        let mut app = enter_code(new_computer()).await;
        app.interaction(
            WorkBudget::discrete("Escape Enter code").allow_draws(3, "The focus returns"),
            |window| window.shortcut("escape"),
        );
        assert!(!has(&mut app, "welcome-code-continue"));
        assert!(has(&mut app, "welcome-enter-code"));
        app.finish();
    }
}

#[gpui::test]
async fn return_under_a_checked_code_opens_nothing(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    type_code(&mut app, INVITE_CODE);
    app.host.line.hold("unfinished_join_for");
    press(&mut app, "welcome-code-continue");
    app.interaction(WorkBudget::discrete("Press Return while the code is checked"), |window| {
        window.shortcut("enter")
    });
    assert!(has(&mut app, "welcome-code-continue"));
    assert!(!has(&mut app, "welcome-create-title"));
    assert_eq!(calls(&app, "unfinished_join_for").len(), 1);
    app.host.line.release("unfinished_join_for");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn continue_on_a_restore_code_restores_the_library(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("restore_from_code");
    answer_with_library(&mut app);
    type_code(&mut app, RESTORE_CODE);
    press(&mut app, "welcome-code-continue");
    assert_eq!(app.host.bootstrap.submitted_codes(), [RESTORE_CODE]);
    assert!(calls(&app, "restore_from_code")[0].contains("access_key_id=none"));
    assert!(has(&mut app, "welcome-setup-cancel"));
    assert!(!has(&mut app, "welcome-code-continue"));
    assert!(calls(&app, "open").is_empty());
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    assert_eq!(calls(&app, "open").len(), 1);
    assert!(!has(&mut app, "welcome-setup-cancel"));
    app.finish();
}

#[gpui::test]
async fn undo_and_redo_change_the_code(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.window.activate_accessibility();
    app.host.line.hold("restore_from_code");
    answer_with_library(&mut app);
    type_code(&mut app, RESTORE_CODE);
    let typed = code_value(&mut app);

    app.interaction(
        WorkBudget::discrete("Undo the code").allow_draws(3, "The field and Continue change"),
        |window| window.shortcut("ctrl-z"),
    );
    assert_eq!(code_value(&mut app), "");
    assert!(!enabled(&mut app.window, "Continue"));

    app.interaction(
        WorkBudget::discrete("Redo the code").allow_draws(3, "The field and Continue change"),
        |window| window.shortcut("ctrl-shift-z"),
    );
    assert_eq!(code_value(&mut app), typed);
    press(&mut app, "welcome-code-continue");
    assert_eq!(app.host.bootstrap.submitted_codes(), [RESTORE_CODE]);
    assert!(calls(&app, "restore_from_code")[0].contains("access_key_id=none"));
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn continue_without_a_key_asks_for_the_s3_key(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    type_code(&mut app, RESTORE_CODE_WITHOUT_KEY);
    press(&mut app, "welcome-code-continue");
    assert!(shows(&mut app, "S3 key"));
    // Add stays off until both parts of the key are typed.
    press(&mut app, "welcome-s3-add");
    assert!(calls(&app, "restore_from_code").is_empty());
    app.finish();
}

#[gpui::test]
async fn add_on_the_s3_key_restores_with_it(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("restore_from_code");
    type_code(&mut app, RESTORE_CODE_WITHOUT_KEY);
    press(&mut app, "welcome-code-continue");
    assert!(shows(&mut app, "S3 key"));
    type_code(&mut app, "AKIAEXAMPLE");
    app.window.shortcut("tab");
    type_code(&mut app, "secret");
    press(&mut app, "welcome-s3-add");
    assert_eq!(app.host.bootstrap.submitted_codes(), [RESTORE_CODE_WITHOUT_KEY]);
    assert!(calls(&app, "restore_from_code")[0].contains("access_key_id=AKIAEXAMPLE"));
    app.finish();
}

#[gpui::test]
async fn continue_on_an_invite_asks_the_name(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    type_code(&mut app, INVITE_CODE);
    press(&mut app, "welcome-code-continue");
    assert!(shows(&mut app, "You are invited to Home music"));
    assert!(has(&mut app, "welcome-join-confirm"));
    assert!(!has(&mut app, "welcome-code-continue"));
    assert!(!enabled(&mut app.window, "Join"));
    type_code(&mut app, "  ");
    assert!(!enabled(&mut app.window, "Join"));
    type_code(&mut app, "Ines");
    assert!(enabled(&mut app.window, "Join"));
    app.finish();
}

#[gpui::test]
async fn join_shows_the_code_to_tell_the_inviter(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.line.hold("join_with_invite");
    let mut app = name_step(host).await;
    press(&mut app, "welcome-join-confirm");
    assert!(calls(&app, "join_with_invite")[0].contains("Ines"));
    assert_eq!(app.host.bootstrap.submitted_codes(), [INVITE_CODE]);
    waiting_for_approval(&mut app);
    assert!(shows(&mut app, "Tell Ana this code"));
    assert!(shows(&mut app, CONFIRMATION));
    assert!(calls(&app, "open").is_empty());
    answer_with_library(&mut app);
    app.host.line.release("join_with_invite");
    app.settle().unwrap();
    assert_eq!(calls(&app, "open").len(), 1);
    app.finish();
}

#[gpui::test]
async fn ok_on_an_ended_invite_shows_enter_code(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    let mut app = name_step(host).await;
    press(&mut app, "welcome-join-confirm");
    assert!(shows(&mut app, "This invite has ended"));
    app.interaction(
        WorkBudget::discrete("Return to Enter code").allow_draws(3, "The sheet opens again"),
        |window| window.click("welcome-ended-ok"),
    );
    assert!(has(&mut app, "welcome-code-continue"));
    assert!(!shows(&mut app, "CVI1 -INV ITE"));
    press(&mut app, "welcome-code-continue");
    assert_eq!(calls(&app, "decode_code_info").len(), 1);
    app.finish();
}

#[gpui::test]
async fn cancel_stops_a_running_restore(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("restore_from_code");
    type_code(&mut app, RESTORE_CODE);
    press(&mut app, "welcome-code-continue");
    answer_with_library(&mut app);
    press(&mut app, "welcome-setup-cancel");
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    assert!(has(&mut app, "welcome-code-continue"));
    assert!(enabled(&mut app.window, "Continue"));
    assert!(calls(&app, "open").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_waiting_restore_says_what_waits_and_why(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("restore_from_code");
    answer_with_library(&mut app);
    type_code(&mut app, RESTORE_CODE);
    press(&mut app, "welcome-code-continue");
    let subject = BridgeMessage { key: "core.pending.subject.snapshot".into(), args: Vec::new() };
    let reason = BridgePendingReason {
        key: "core.pending.reason.storage".into(),
        detail: Some("the fixture's storage refused the request".into()),
        causes: Vec::new(),
    };
    let records = vec![BridgePendingRecord { subject, reason }];
    let status = BridgeBootstrapStatus::Pending { records };
    app.host.bootstrap.state(BridgeBootstrapState { status, cancellable: true, unanswered: false });
    app.settle().unwrap();

    assert!(shows(&mut app, "A saved copy of the library"));
    assert!(shows(&mut app, "Sync request failed"));
    assert!(shows(&mut app, "Details"));
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn a_changed_restore_count_draws_the_bar_once(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("restore_from_code");
    answer_with_library(&mut app);
    type_code(&mut app, RESTORE_CODE);
    press(&mut app, "welcome-code-continue");
    app.host.bootstrap.step(downloading(30));
    app.settle().unwrap();
    let counts = app.counted(WorkBudget::discrete("Show the next restore count"), |app| {
        app.host.bootstrap.step(downloading(50))
    });
    let bar = std::any::type_name::<GpuiProgressTrack>();
    let drawn: usize = counts
        .values()
        .filter_map(|work| work.renders.get(bar))
        .flat_map(|instances| instances.values())
        .sum();
    assert_eq!(drawn, 1);
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn continue_on_a_pairing_code_shows_the_code_to_check(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    app.host.line.hold("join_with_pairing");
    type_code(&mut app, PAIRING_CODE);
    press(&mut app, "welcome-code-continue");
    assert_eq!(app.host.bootstrap.submitted_codes(), [PAIRING_CODE]);
    waiting_for_approval(&mut app);
    assert!(shows(&mut app, "Check that your other device shows this code"));
    assert!(shows(&mut app, CONFIRMATION));
    app.finish();
}

#[gpui::test]
async fn pairing_that_cannot_be_cancelled_shows_no_cancel(_cx: &mut TestAppContext) {
    let host = new_computer();
    let status = BridgeBootstrapStatus::Connecting;
    host.bootstrap.first_state(BridgeBootstrapState {
        status,
        cancellable: false,
        unanswered: false,
    });
    let mut app = enter_code(host).await;
    app.host.line.hold("join_with_pairing");
    type_code(&mut app, PAIRING_CODE);

    press(&mut app, "welcome-code-continue");

    assert_eq!(app.host.bootstrap.submitted_codes(), [PAIRING_CODE]);
    assert!(!has(&mut app, "welcome-code-continue"));
    assert!(shows(&mut app, "Connecting…"));
    assert!(!has(&mut app, "welcome-setup-cancel"));
    app.finish();
}

#[gpui::test]
async fn escape_on_the_s3_key_goes_back_to_the_code(_cx: &mut TestAppContext) {
    let mut app = enter_code(new_computer()).await;
    type_code(&mut app, RESTORE_CODE_WITHOUT_KEY);
    press(&mut app, "welcome-code-continue");
    type_code(&mut app, "AKIAEXAMPLE");

    app.interaction(
        WorkBudget::discrete("Escape the S3 key").allow_draws(3, "The code takes its place"),
        |window| window.shortcut("escape"),
    );

    assert!(has(&mut app, "welcome-code-continue"));
    assert!(!has(&mut app, "welcome-s3-add"));
    assert!(calls(&app, "restore_from_code").is_empty());
    app.finish();
}

/// The scanner over the first screen, with the camera opened.
async fn scanner(host: FakeBridgeHost) -> FakeApp {
    let mut app = welcome(host).await;
    app.interaction(
        WorkBudget::discrete("Open the scanner")
            .allow_draws(3, "The sheet opens and takes the focus"),
        |window| window.click("welcome-scan-code"),
    );
    assert_eq!(app.camera.openings(), 1);
    app
}

mod scan_code_opens_scanner {
    use super::*;

    #[gpui::test]
    async fn enter_code_with_no_camera(_cx: &mut TestAppContext) {
        let mut app = scanner(new_computer()).await;
        assert!(app.camera.send(0, Err(CameraFailure::Unavailable)));
        app.settle().unwrap();
        assert!(shows(&mut app, "Scan a code"));
        assert!(shows(&mut app, "No camera available."));
        assert!(enabled(&mut app.window, "Cancel"));
        assert!(has(&mut app, "qr-scanner-enter-code"));
        press(&mut app, "qr-scanner-enter-code");
        assert!(has(&mut app, "welcome-code-continue"));
        assert!(calls(&app, "restore_from_code").is_empty());
        assert!(calls(&app, "join_with_invite").is_empty());
        assert!(calls(&app, "join_with_pairing").is_empty());
        app.finish();
    }

    #[gpui::test]
    async fn cancel_with_no_camera(_cx: &mut TestAppContext) {
        let mut app = scanner(new_computer()).await;
        assert!(app.camera.send(0, Err(CameraFailure::Unavailable)));
        app.settle().unwrap();
        app.interaction(
            WorkBudget::discrete("Close the scanner with no camera")
                .allow_draws(3, "The focus returns"),
            |window| window.click("qr-scanner-cancel"),
        );
        assert!(!has(&mut app, "qr-scanner-cancel"));
        app.finish();
    }
}

#[gpui::test]
async fn cancel_closes_scanner(_cx: &mut TestAppContext) {
    let mut app = scanner(new_computer()).await;
    app.interaction(
        WorkBudget::discrete("Close the scanner").allow_draws(3, "The focus returns"),
        |window| window.click("qr-scanner-cancel"),
    );
    assert_eq!(app.camera.running(), 0);
    assert!(!has(&mut app, "welcome-code-continue"));
    assert!(has(&mut app, "welcome-scan-code"));
    app.finish();
}

/// Restore this library over the main window, which the Sync page's restore code fix opens.
async fn restore_over() -> FakeApp {
    let mut app = FakeApp::open(new_restore_code(BridgeStoredAt::Cloud)).await;
    app.settle().unwrap();
    let mut settings = app.open_companion(RootView::show_settings);
    for id in ["settings-pane-1", "library-sync", "sync-fix"] {
        settings.click(id);
        app.settle().unwrap();
    }
    app
}

#[gpui::test]
async fn enter_code_over_a_restore_goes_back_to_the_code_field(_cx: &mut TestAppContext) {
    let mut app = restore_over().await;
    app.window.activate_accessibility();
    press(&mut app, "welcome-code-scan");
    assert!(app.camera.send(0, Err(CameraFailure::Unavailable)));
    app.settle().unwrap();

    press(&mut app, "qr-scanner-enter-code");

    assert!(shows(&mut app, "Restore this library"));
    assert!(!has(&mut app, "qr-scanner-enter-code"));
    type_code(&mut app, "NEW");
    assert_eq!(code_value(&mut app), "NEW");
    assert_eq!(app.camera.openings(), 1);
    assert!(calls(&app, "restore_from_code").is_empty());
    app.finish();
}

#[gpui::test]
async fn scanned_code_starts_restore(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.line.hold("restore_from_code");
    let mut app = scanner(host).await;
    app.counted(
        WorkBudget::discrete("Scan a restore code")
            .allow_draws(8, "The scanner closes and the restore's progress takes over"),
        |app| assert!(app.camera.send(0, Ok(CameraFrame::new(code_picture(RESTORE_CODE))))),
    );
    assert_eq!(app.host.bootstrap.submitted_codes(), [RESTORE_CODE]);
    assert_eq!(calls(&app, "restore_from_code").len(), 1);
    assert_eq!(app.camera.running(), 0);
    assert!(has(&mut app, "welcome-setup-cancel"));
    assert!(calls(&app, "open").is_empty());
    answer_with_library(&mut app);
    app.host.line.release("restore_from_code");
    app.settle().unwrap();
    assert_eq!(calls(&app, "open").len(), 1);
    app.finish();
}

#[gpui::test]
async fn an_unfinished_join_resumes_on_the_first_showing(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.unfinished_join(invite());
    host.line.hold("resume_join");
    let mut app = welcome(host).await;
    assert_eq!(calls(&app, "resume_join").len(), 1);
    assert!(calls(&app, "resume_restore").is_empty());
    waiting_for_approval(&mut app);
    assert!(shows(&mut app, "Tell Ana this code"));
    app.finish();
}

#[gpui::test]
async fn join_on_a_failed_resumed_join_goes_on_with_it(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.unfinished_join(invite());
    host.bootstrap.answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    let mut app = welcome(host).await;
    press(&mut app, "welcome-code-join");
    assert_eq!(app.host.line.arguments("unfinished_join_for"), [invite().metadata.library_id]);
    assert_eq!(app.host.line.arguments("resume_join").len(), 2);
    assert!(shows(&mut app, "This invite has ended"));
    app.finish();
}

#[gpui::test]
async fn discarding_a_damaged_installation_lists_what_is_under_way_again(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.damaged_join("damaged-library".into());
    host.bootstrap.unfinished_join(invite());
    host.line.hold("resume_join");
    let mut app = welcome(host).await;
    assert!(shows(&mut app, "Unfinished join that cannot be read"));
    press(&mut app, "welcome-discard");
    press(&mut app, "alert-answer-0");
    assert_eq!(calls(&app, "discard_unfinished_installation").len(), 1);
    assert_eq!(calls(&app, "resume_join").len(), 1);
    app.finish();
}

#[gpui::test]
async fn ok_on_an_ended_resumed_join_returns_to_the_first_screen(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.unfinished_join(invite());
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    let mut app = welcome(host).await;
    assert!(shows(&mut app, "This invite has ended"));
    app.interaction(
        WorkBudget::discrete("Leave the ended join")
            .allow_draws(3, "The home draws its logo again when it comes back"),
        |window| window.click("welcome-ended-ok"),
    );
    assert!(has(&mut app, "welcome-create"));
    assert!(!has(&mut app, "welcome-code-continue"));
    app.finish();
}

#[gpui::test]
async fn ok_on_an_invite_typed_after_a_resumed_restore_shows_enter_code(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.unfinished_restore("library-2".into());
    host.bootstrap.answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    let mut app = welcome(host).await;
    type_code(&mut app, INVITE_CODE);
    press(&mut app, "welcome-code-continue");
    type_code(&mut app, "Ines");
    press(&mut app, "welcome-join-confirm");
    press(&mut app, "welcome-ended-ok");
    assert!(has(&mut app, "welcome-code-continue"));
    app.finish();
}

#[gpui::test]
async fn a_request_that_leaves_no_join_under_way_says_something_went_wrong(
    _cx: &mut TestAppContext,
) {
    let host = new_computer();
    let missing = BridgeError::diagnostic(BridgeErrorCategory::Internal, "no join is under way");
    host.bootstrap.answer(Err(missing));
    let mut app = name_step(host).await;
    press(&mut app, "welcome-join-confirm");
    assert!(has(&mut app, "welcome-code-continue"));
    let texts = app.window.painted_texts();
    assert!(texts.iter().any(|(text, _)| text.starts_with("Something went wrong")), "{texts:?}");
    app.finish();
}
