use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeLibraryState, BridgeOpenError,
    BridgeReplacedBy,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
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

fn calls(app: &FakeApp, name: &str) -> usize {
    app.host.line.calls().iter().filter(|call| call.name == name).count()
}

fn shows(app: &mut FakeApp, text: &str) -> bool {
    app.window.painted_texts().iter().any(|(painted, _)| painted == text)
}

fn has(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

fn press(app: &mut FakeApp, id: &'static str) {
    app.interaction(
        WorkBudget::discrete("Press a reset control").allow_draws(
            13,
            "The reset and the open show their steps, then each of the library's first answers",
        ),
        |window| window.click(id),
    );
}

/// A computer whose library fails to open with core's offer of a reset.
fn resettable() -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.open =
        Err(BridgeOpenError::ResetFromCloud { error: diagnostic(BridgeErrorCategory::Database) });
    FakeBridgeHost::with_library(library)
}

/// A computer whose listing has a library whose reset or restore stopped partway, after one
/// that can't open.
fn stopped(by: BridgeReplacedBy) -> FakeBridgeHost {
    let mut broken = FakeLibrary::new("broken");
    broken.library.state = BridgeLibraryState::NameUnreadable;
    let mut library = FakeLibrary::new("library-2");
    library.library.state = BridgeLibraryState::ReplacementUnfinished {
        by,
        line_key: "core.error.replacement_unfinished.reset".into(),
    };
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
            .allow_draws(8, "The reset shows its steps before it says why it failed"),
        |window| choose_line(window, title),
    );
}

#[gpui::test]
async fn a_failed_open_offers_reset_from_cloud(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    assert!(shows(&mut app, "Something is wrong with this library’s data."));
    assert!(!has(&mut app, "retry-library"));
    press(&mut app, "reset-library");
    assert!(shows(&mut app, "Could not open"));
    assert!(shows(&mut app, "Something is wrong with this library’s data."));
    assert_eq!(calls(&app, "confirm_reset"), 0);
    press(&mut app, "reset-from-cloud");
    assert!(shows(&mut app, "You will lose edits on this computer that have not synced."));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "alert-answer-0");
    assert_eq!(calls(&app, "prepare_device_reset"), 1);
    assert_eq!(calls(&app, "confirm_reset"), 1);
    assert!(!has(&mut app, "reset-from-cloud"));
    app.finish();
}

#[gpui::test]
async fn cancel_leaves_the_reset_screen(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "reset-cancel");
    assert!(has(&mut app, "open-library-library-1"));
    assert_eq!(calls(&app, "confirm_reset"), 0);
    app.finish();
}

#[gpui::test]
async fn a_failed_reset_retries_without_the_warning(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "reset-from-cloud");
    app.host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    press(&mut app, "alert-answer-0");
    assert!(shows(&mut app, "Could not reset from cloud"));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "reset-retry");
    assert_eq!(calls(&app, "confirm_reset"), 2);
    assert!(!has(&mut app, "reset-retry"));
    app.finish();
}

#[gpui::test]
async fn a_confirmed_reset_refused_its_sign_in_signs_in_and_resets(_cx: &mut TestAppContext) {
    let mut app = welcome(resettable()).await;
    press(&mut app, "reset-library");
    press(&mut app, "reset-from-cloud");
    app.host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::SignedOut {
        provider: BridgeCloudProvider::Dropbox,
    })));
    press(&mut app, "alert-answer-0");
    assert!(shows(&mut app, "Could not reset from cloud"));
    assert!(shows(&mut app, "Signed out of Dropbox"));
    assert!(!has(&mut app, "reset-retry"));
    answer_with_library(&app.host, "library-1");
    press(&mut app, "reset-sign-in");
    assert_eq!(calls(&app, "confirm_reset_signed_in"), 1);
    assert_eq!(calls(&app, "confirm_reset"), 1);
    assert!(!has(&mut app, "reset-sign-in"));
    app.finish();
}

#[gpui::test]
async fn a_stopped_reset_finishes_from_the_menu(_cx: &mut TestAppContext) {
    let host = stopped(BridgeReplacedBy::Reset);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish reset from cloud");
    assert!(shows(&mut app, "Finish reset from cloud?"));
    answer_with_library(&app.host, "library-2");
    press(&mut app, "reset-finish");
    assert_eq!(calls(&app, "resume_replacement"), 2);
    assert!(!has(&mut app, "reset-finish"));
    app.finish();
}

#[gpui::test]
async fn a_refused_sign_in_offers_to_sign_in_again(_cx: &mut TestAppContext) {
    let host = stopped(BridgeReplacedBy::Reset);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::SignedOut {
        provider: BridgeCloudProvider::Dropbox,
    })));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish reset from cloud");
    assert!(shows(&mut app, "Sign in again…"));
    answer_with_library(&app.host, "library-2");
    press(&mut app, "reset-sign-in");
    assert_eq!(calls(&app, "finish_reset_signed_in"), 1);
    assert!(!has(&mut app, "reset-sign-in"));
    app.finish();
}

#[gpui::test]
async fn an_open_of_a_stopped_reset_finishes_it(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.open = Err(BridgeOpenError::ReplacementUnfinished {
        by: BridgeReplacedBy::Reset,
        error: diagnostic(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Reset,
        }),
    });
    let host = FakeBridgeHost::with_library(library);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    assert!(shows(&mut app, "Finish reset from cloud?"));
    assert_eq!(calls(&app, "resume_replacement"), 1);
    press(&mut app, "reset-close");
    assert!(has(&mut app, "open-library-library-1"));
    app.finish();
}

#[gpui::test]
async fn a_stopped_restore_finishes_from_the_menu(_cx: &mut TestAppContext) {
    let host = stopped(BridgeReplacedBy::Restore);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network)));
    let mut app = welcome(host).await;
    finish_from_menu(&mut app, "Finish restoring");
    assert_eq!(calls(&app, "resume_replacement"), 1);
    assert!(shows(&mut app, "Finish restoring this library"));
    assert!(has(&mut app, "welcome-code-scan"));
    press(&mut app, "welcome-code-cancel");
    assert!(has(&mut app, "library-more-library-2"));
    assert!(!shows(&mut app, "Finish restoring this library"));
    app.finish();
}
