use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_reset_words, BridgeBootstrapState, BridgeBootstrapStatus, BridgeCloudProvider,
    BridgeError, BridgeErrorCategory, BridgeLibraryState, BridgeOpenError, BridgeReplacedBy,
    BridgeStoredAt,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::welcome_screen::computer_not_reached;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::welcome_interaction_tests::choose_line;
use crate::FakeApp;

fn diagnostic(category: BridgeErrorCategory) -> BridgeError {
    BridgeError::diagnostic(category, "The fixture fails it")
}

async fn welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

fn shows(app: &mut FakeApp, text: &str) -> bool {
    app.window.painted_texts().iter().any(|(painted, _)| painted.replace('\u{a0}', " ") == text)
}

fn has(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

fn press(app: &mut FakeApp, id: &'static str) {
    app.interaction(
        WorkBudget::discrete("Press a reset control").allow_draws(
            14,
            "The sign-in, the reset and the open show their steps, then each of the library's \
             first answers",
        ),
        |window| window.click(id),
    );
}

/// Where a library that another computer keeps is stored.
fn on_anas_mac() -> BridgeStoredAt {
    BridgeStoredAt::Computer { name: "Ana’s Mac".into() }
}

/// A computer whose library is stored at `from` and fails to open with core's offer of a reset.
fn resettable_from(from: BridgeStoredAt) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    let error = diagnostic(BridgeErrorCategory::Database);
    library.open = Err(BridgeOpenError::ResetOffered { from, error });
    FakeBridgeHost::with_library(library)
}

/// [`resettable_from`] the cloud.
fn resettable() -> FakeBridgeHost {
    resettable_from(BridgeStoredAt::Cloud)
}

fn reset_stopped(from: BridgeStoredAt) -> BridgeLibraryState {
    let line = bridge_reset_words(from.clone()).unfinished;
    BridgeLibraryState::ResetUnfinished { from, line }
}

fn restore_stopped() -> BridgeLibraryState {
    BridgeLibraryState::RestoreUnfinished {
        line_key: "core.error.replacement_unfinished.restore".into(),
    }
}

/// A computer whose listing has a library whose reset or restore stopped partway, as `state`
/// says, after one that can't be read, so that the launch shows the list.
fn stopped(state: BridgeLibraryState) -> FakeBridgeHost {
    let mut broken = FakeLibrary::new("broken");
    let error = diagnostic(BridgeErrorCategory::Database);
    broken.library.state = BridgeLibraryState::Unreadable { error };
    let mut library = FakeLibrary::new("library-2");
    library.library.state = state;
    let mut host = FakeBridgeHost::empty_device();
    host.libraries = vec![Arc::new(broken), Arc::new(library)];
    host
}

/// Answer the next setup call with the library it made.
fn answer_with_library(host: &FakeBridgeHost, id: &str) {
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new(id))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
}

/// Choose the finishing line of the stopped library's menu.
fn finish_from_menu(app: &mut FakeApp, title: &'static str) {
    app.interaction(
        WorkBudget::discrete("Open a library's menu").allow_draws(3, "The menu opens over it"),
        |window| window.click("library-more-library-2"),
    );
    app.interaction(
        WorkBudget::discrete("Finish what stopped")
            .allow_draws(9, "The open and the finishing show before the app says why it failed"),
        |window| choose_line(window, title),
    );
}

fn signed_out_of_dropbox() -> BridgeError {
    diagnostic(BridgeErrorCategory::SignedOut { provider: BridgeCloudProvider::Dropbox })
}

/// A reset from the reset screen that Dropbox refused the saved sign-in of.
async fn refused_reset() -> FakeApp {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "ask-to-reset");
    app.host.bootstrap.answer(Err(signed_out_of_dropbox()));
    press(&mut app, "alert-answer-0");
    app
}

/// Run the app as far as it goes while the fixture holds a call, handing on the other answers.
fn run_holding(app: &mut FakeApp) {
    app.cx.run_until_parked();
    while app.host.line.hand_on_next() {
        app.cx.run_until_parked();
    }
}

/// Press Sign in again…, whose `call` the test holds: the resetting screen says that it signs
/// in, with Cancel. The call's answer, once handed on, opens `library_id`.
fn sign_in_held(app: &mut FakeApp, call: &str, library_id: &str) {
    app.host.line.hold(call);
    answer_with_library(&app.host, library_id);
    app.window.click("reset-sign-in");
    run_holding(app);
    assert!(shows(app, "Signing in to Dropbox in your browser…"));
    assert!(has(app, "reset-sign-in-cancel"));
}

/// Sign in again, then cancel while the sign-in of `call` waits, which the fake then ends as
/// cancelled: the screen the reset started from shows what it did before.
fn cancel_sign_in(app: &mut FakeApp, call: &str, library_id: &str) {
    let budget = WorkBudget::discrete("Give up a reset's sign-in").allow_draws(
        14,
        "The resetting screen shows the sign-in, then the screen it started from comes back",
    );
    app.counted(budget, |app| {
        sign_in_held(app, call, library_id);
        app.window.click("reset-sign-in-cancel");
        app.host.line.release(call);
    });
    assert!(shows(app, "Signed out of Dropbox"));
    assert!(has(app, "reset-sign-in"));
}

#[gpui::test]
async fn a_failed_open_offers_reset_from_cloud(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    assert!(shows(&mut app, "Something is wrong with this library’s data."));
    assert!(!has(&mut app, "retry-library"));
    press(&mut app, "reset-library");
    assert!(shows(&mut app, "Could not open"));
    assert!(shows(&mut app, "Something is wrong with this library’s data."));
    assert_eq!(app.host.line.call_count("confirm_reset"), 0);
    press(&mut app, "ask-to-reset");
    assert!(shows(&mut app, "You will lose edits on this computer that have not synced."));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "alert-answer-0");
    assert_eq!(app.host.line.call_count("prepare_device_reset"), 1);
    assert_eq!(app.host.line.call_count("confirm_reset"), 1);
    assert!(!has(&mut app, "ask-to-reset"));
    app.finish();
}

/// Reset a library stored at `from`, which fails: each screen on the way names `place`.
async fn reset_names(from: BridgeStoredAt, place: &str) {
    let mut app = welcome(resettable_from(from)).await;
    assert!(shows(&mut app, &format!("Reset from {place}…")));
    press(&mut app, "reset-library");
    assert!(shows(&mut app, &format!("Reset from {place}…")));
    press(&mut app, "ask-to-reset");
    assert!(shows(&mut app, &format!("Reset from {place}?")));
    app.host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    press(&mut app, "alert-answer-0");
    assert!(shows(&mut app, &format!("Could not reset from {place}")));
    app.finish();
}

mod a_reset_of_a_kept_library_names_where_it_is_kept {
    use super::*;

    #[gpui::test]
    async fn on_another_computer(_cx: &mut TestAppContext) {
        reset_names(on_anas_mac(), "Ana’s Mac").await;
    }

    #[gpui::test]
    async fn on_this_computer(_cx: &mut TestAppContext) {
        reset_names(BridgeStoredAt::ThisComputer, "shared copy").await;
    }
}

/// Finish the stopped reset of a library stored at `from` with the menu's `finish`, which fails:
/// the library's line and the question name `place`.
async fn stopped_reset_names(from: BridgeStoredAt, finish: &'static str, place: &str) {
    let host = stopped(reset_stopped(from));
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    let line = format!("Reset from {place} did not finish.");
    assert!(shows(&mut app, &line));
    finish_from_menu(&mut app, finish);
    assert!(shows(&mut app, &format!("{finish}?")));
    assert!(shows(&mut app, &line));
    app.finish();
}

mod a_stopped_reset_of_a_kept_library_names_where_it_is_kept {
    use super::*;

    #[gpui::test]
    async fn on_another_computer(_cx: &mut TestAppContext) {
        stopped_reset_names(on_anas_mac(), "Finish reset from Ana’s Mac", "Ana’s Mac").await;
    }

    #[gpui::test]
    async fn on_this_computer(_cx: &mut TestAppContext) {
        let finish = "Finish reset from shared copy";
        stopped_reset_names(BridgeStoredAt::ThisComputer, finish, "shared copy").await;
    }
}

#[gpui::test]
async fn cancel_leaves_the_reset_screen(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "reset-cancel");
    assert!(has(&mut app, "open-library-library-1"));
    assert_eq!(app.host.line.call_count("confirm_reset"), 0);
    app.finish();
}

#[gpui::test]
async fn a_failed_reset_retries_without_the_warning(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "ask-to-reset");
    app.host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    press(&mut app, "alert-answer-0");
    assert!(shows(&mut app, "Could not reset from cloud"));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "reset-retry");
    assert_eq!(app.host.line.call_count("confirm_reset"), 2);
    assert!(!has(&mut app, "reset-retry"));
    app.finish();
}

#[gpui::test]
async fn signing_in_again_on_the_reset_screen_resets(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "ask-to-reset");
    app.host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::SignedOut {
        provider: BridgeCloudProvider::Dropbox,
    })));
    press(&mut app, "alert-answer-0");
    assert!(shows(&mut app, "Could not reset from cloud"));
    assert!(shows(&mut app, "Signed out of Dropbox"));
    assert!(!has(&mut app, "reset-retry"));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "reset-sign-in");
    let signed_in = app.host.line.arguments("confirm_reset_signed_in");
    assert_eq!(signed_in.len(), 1, "{signed_in:?}");
    assert!(signed_in[0].starts_with("library-1"), "{signed_in:?}");
    assert_eq!(app.host.line.call_count("confirm_reset"), 1);
    assert!(!has(&mut app, "reset-sign-in"));
    assert!(shows(&mut app, "No albums"));
    app.finish();
}

#[gpui::test]
async fn cancel_gives_up_a_reset_s_sign_in_and_shows_its_failure_again(_cx: &mut TestAppContext) {
    let mut app = refused_reset().await;
    cancel_sign_in(&mut app, "confirm_reset_signed_in", "library-1");
    assert!(shows(&mut app, "Could not reset from cloud"));
    app.finish();
}

#[gpui::test]
async fn cancelling_a_sign_in_of_an_unfinished_reset(_cx: &mut TestAppContext) {
    let host = stopped(reset_stopped(BridgeStoredAt::Cloud));
    host.bootstrap.answer(Err(signed_out_of_dropbox()));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish reset from cloud");
    cancel_sign_in(&mut app, "finish_reset_signed_in", "library-2");
    assert!(shows(&mut app, "Finish reset from cloud?"));
    app.finish();
}

#[gpui::test]
async fn a_reset_under_way_offers_no_cancel(_cx: &mut TestAppContext) {
    let mut app = refused_reset().await;
    let budget = WorkBudget::discrete("Reset after the sign-in").allow_draws(
        17,
        "The sign-in, the reset's finishing step and the open each show, then each of the \
         library's first answers",
    );
    app.counted(budget, |app| {
        sign_in_held(app, "confirm_reset_signed_in", "library-1");
        app.host.bootstrap.state(BridgeBootstrapState {
            status: BridgeBootstrapStatus::Committing,
            cancellable: false,
            unanswered: false,
        });
        run_holding(app);
        assert!(shows(app, "Finishing…"));
        assert!(!has(app, "reset-sign-in-cancel"));
        app.host.line.release("confirm_reset_signed_in");
    });
    assert!(!has(&mut app, "reset-sign-in"));
    assert_eq!(app.host.line.call_count("open"), 1);
    app.finish();
}

#[gpui::test]
async fn a_stopped_reset_finishes_from_the_menu(_cx: &mut TestAppContext) {
    let host = stopped(reset_stopped(BridgeStoredAt::Cloud));
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish reset from cloud");
    assert!(shows(&mut app, "Finish reset from cloud?"));
    answer_with_library(&app.host, "library-2");
    press(&mut app, "reset-finish");
    assert_eq!(app.host.line.call_count("finish_reset"), 2);
    assert!(!has(&mut app, "reset-finish"));
    app.finish();
}

#[gpui::test]
async fn a_refused_sign_in_offers_to_sign_in_again(_cx: &mut TestAppContext) {
    let host = stopped(reset_stopped(BridgeStoredAt::Cloud));
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::SignedOut {
        provider: BridgeCloudProvider::Dropbox,
    })));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish reset from cloud");
    assert!(shows(&mut app, "Sign in again…"));
    answer_with_library(&app.host, "library-2");
    press(&mut app, "reset-sign-in");
    assert_eq!(app.host.line.call_count("finish_reset_signed_in"), 1);
    assert!(!has(&mut app, "reset-sign-in"));
    app.finish();
}

#[gpui::test]
async fn an_open_that_could_not_finish_a_reset_offers_it(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.open = Err(BridgeOpenError::ResetUnfinished {
        from: BridgeStoredAt::Cloud,
        error: diagnostic(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Reset,
        }),
    });
    let host = FakeBridgeHost::with_library(library);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    assert!(shows(&mut app, "Finish reset from cloud?"));
    assert_eq!(app.host.line.call_count("finish_reset"), 1);
    press(&mut app, "reset-close");
    assert!(has(&mut app, "open-library-library-1"));
    app.finish();
}

#[gpui::test]
async fn a_stopped_restore_finishes_from_the_menu(_cx: &mut TestAppContext) {
    let host = stopped(restore_stopped());
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish restoring");
    assert_eq!(app.host.line.call_count("finish_restore"), 1);
    assert!(shows(&mut app, "Finish restoring this library"));
    assert!(has(&mut app, "welcome-code-scan"));
    press(&mut app, "welcome-code-cancel");
    assert!(has(&mut app, "library-more-library-2"));
    assert!(!shows(&mut app, "Finish restoring this library"));
    app.finish();
}

#[gpui::test]
async fn try_again_goes_on_with_a_restore_that_did_not_reach_the_computer(
    _cx: &mut TestAppContext,
) {
    let host = stopped(restore_stopped());
    host.bootstrap.answer(Err(computer_not_reached()));
    host.bootstrap.answer(Err(computer_not_reached()));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish restoring");
    assert!(shows(&mut app, "The computer that keeps this library does not answer"));
    assert_eq!(app.host.line.call_count("finish_restore"), 1);
    press(&mut app, "welcome-code-try-again");
    assert_eq!(app.host.line.call_count("finish_restore"), 2);
    app.finish();
}
