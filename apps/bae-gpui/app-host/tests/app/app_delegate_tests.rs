use bae_gpui::RootView;
use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeOpenError, BridgeReplacedBy, BridgeStoredAt,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::FakeApp;

fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::diagnostic(category, detail)
}

/// bae launched over one library, whose open fails with `error`.
async fn launched(id: &str, error: BridgeOpenError) -> FakeApp {
    let mut library = FakeLibrary::new(id);
    library.open = Err(error);
    let host = FakeBridgeHost::with_library(library);
    host.bootstrap.answer(Err(diagnostic(BridgeErrorCategory::Network, "offline")));
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

fn unfinished(by: BridgeReplacedBy, detail: &str) -> BridgeOpenError {
    let error = diagnostic(BridgeErrorCategory::ReplacementUnfinished { by }, detail);
    match by {
        BridgeReplacedBy::Reset => {
            BridgeOpenError::ResetUnfinished { from: BridgeStoredAt::Cloud, error }
        }
        BridgeReplacedBy::Restore => BridgeOpenError::RestoreUnfinished { error },
    }
}

/// The arguments of each call that goes on with a replacement.
fn resumed(app: &FakeApp) -> Vec<String> {
    app.host.line.arguments("resume_replacement")
}

fn has(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

#[gpui::test]
async fn unfinished_replacement_lands_on_its_call(_cx: &mut TestAppContext) {
    // No work budget: the screens show at launch, with no input.
    let mut restore =
        launched("lib-01", unfinished(BridgeReplacedBy::Restore, "restore_device")).await;
    assert!(has(&mut restore, "welcome-code-scan"));
    assert_eq!(resumed(&restore), ["lib-01, by=restore"]);
    restore.finish();

    let mut reset = launched("lib-02", unfinished(BridgeReplacedBy::Reset, "reset_device")).await;
    assert!(has(&mut reset, "reset-close"));
    assert_eq!(resumed(&reset), ["lib-02, by=reset"]);
    reset.finish();
}

#[gpui::test]
async fn other_open_failures_have_no_recovery(_cx: &mut TestAppContext) {
    // No work budget: the failure shows at launch, with no input.
    let error = diagnostic(BridgeErrorCategory::DatabaseDamaged, "damaged database");
    let reset = BridgeOpenError::ResetOffered { from: BridgeStoredAt::Cloud, error };
    let mut app = launched("lib-01", reset).await;
    assert!(has(&mut app, "open-library-lib-01"));
    assert!(!has(&mut app, "reset-cancel"), "the reset is offered, not started");
    assert!(resumed(&app).is_empty());
    app.finish();
}

#[gpui::test]
async fn failed_open_lands_home(_cx: &mut TestAppContext) {
    // No work budget: the failure shows at launch, with no input.
    let error = diagnostic(BridgeErrorCategory::Network, "offline");
    let mut app = launched("lib-02", BridgeOpenError::Failed { error }).await;
    assert!(has(&mut app, "open-library-lib-02"));
    assert!(resumed(&app).is_empty());
    app.finish();
}

#[gpui::test]
async fn leaving_finishing_returns_to_welcome(_cx: &mut TestAppContext) {
    let mut app = launched("lib-01", unfinished(BridgeReplacedBy::Restore, "restore_device")).await;
    let budget = WorkBudget::discrete("Leave the screen that finishes a restore")
        .allow_draws(3, "The welcome draws its list once the read answers");
    app.interaction(budget, |window| window.click("welcome-code-cancel"));
    assert!(has(&mut app, "open-library-lib-01"));
    assert!(!has(&mut app, "welcome-code-scan"));
    app.finish();
}

/// How many times the app told core that a window of it became active.
fn came_to_front(app: &FakeApp) -> usize {
    app.host.line.call_count("came_to_front")
}

#[gpui::test]
async fn core_hears_the_welcome_window_become_active(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    app.window.visual.deactivate_window();
    app.settle().unwrap();

    let before = came_to_front(&app);
    let budget = WorkBudget::discrete("Activate the welcome window")
        .allow_draws(2, "A window draws its title bar as active");
    app.counted(budget, |app| app.window.visual.update(|window, _| window.activate_window()));
    assert_eq!(came_to_front(&app), before + 1);
    app.finish();
}

#[gpui::test]
async fn core_hears_each_window_become_active(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut settings = app.open_companion(RootView::show_settings);
    settings.visual.deactivate_window();
    app.settle().unwrap();
    let activation = |interaction| {
        WorkBudget::discrete(interaction).allow_draws(2, "A window draws its title bar as active")
    };

    let before = came_to_front(&app);
    app.counted(activation("Activate the main window"), |app| {
        app.window.visual.update(|window, _| window.activate_window())
    });
    assert_eq!(came_to_front(&app), before + 1);

    app.counted(activation("Activate the Settings window"), |_| {
        settings.visual.update(|window, _| window.activate_window())
    });
    assert_eq!(came_to_front(&app), before + 2);
    app.close_windows_beside_the_main_one();
    app.finish();
}
