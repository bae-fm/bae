use bae_gpui_bae_kit::{BridgeError, BridgeQueueWait};
use bae_gpui_fake_core::{FakeLibrary, RecordedCall};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

async fn transfers() -> Settings {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.show_page("settings-pane-3");
    settings
}

/// The value of the pop-up that a screen reader calls `label`.
fn chosen(settings: &mut Settings, label: &str) -> serde_json::Value {
    settings.node("ComboBox", label)["aria"]["value"].clone()
}

fn switched_on(settings: &mut Settings, label: &str) -> bool {
    settings.node("Switch", label)["aria"]["toggled"] == "True"
}

/// Opens the pop-up `id` and moves its menu's mark by `keys`.
fn mark_choice(settings: &mut Settings, id: &'static str, keys: &str) {
    settings.window.click(id);
    settings.app.settle().expect("the menu opens");
    settings.window.shortcut(keys);
    settings.app.settle().expect("the menu marks the choice");
}

#[gpui::test]
async fn download_pause_shows_only_once_read(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("library-1");
    library.answer_download_counts(Err(BridgeError::internal("The queue cannot be read yet")));
    let mut settings = Settings::open(library).await;
    settings.show_page("settings-pane-3");
    let painted = settings.window.painted_semantics();
    let switches = painted
        .into_iter()
        .filter(|(semantics, _)| semantics.native == "Switch")
        .filter_map(|(semantics, _)| semantics.label)
        .collect::<Vec<_>>();
    assert_eq!(switches, ["Pause uploads"]);

    settings.app.host.libraries[0].answer_download_counts(Ok(Some(BridgeQueueWait::Paused)));
    settings.app.settle().expect("core says the downloads are paused");
    assert!(switched_on(&mut settings, "Pause downloads"));
    settings.node("Tab", "Transfers, Downloads paused");
    settings.finish();
}

#[gpui::test]
async fn pausing_uploads_shows_the_uploads_badge(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;

    let budget = WorkBudget::discrete("pausing_uploads_shows_the_uploads_badge")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-pause-uploads"));
    assert_eq!(calls, [RecordedCall::new("set_sync_paused", "true")]);
    assert!(switched_on(&mut settings, "Pause uploads"));
    assert!(!switched_on(&mut settings, "Pause downloads"));
    settings.node("Tab", "Transfers, Uploads paused");
    settings.finish();
}

#[gpui::test]
async fn pausing_downloads_shows_the_downloads_badge(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;

    let budget = WorkBudget::discrete("pausing_downloads_shows_the_downloads_badge")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-pause-downloads"));
    assert_eq!(calls, [RecordedCall::new("set_downloads_paused", "true")]);
    assert!(switched_on(&mut settings, "Pause downloads"));
    assert!(!switched_on(&mut settings, "Pause uploads"));
    settings.node("Tab", "Transfers, Downloads paused");
    settings.finish();
}

#[gpui::test]
async fn changing_uploads_leaves_the_download_limit(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    mark_choice(&mut settings, "settings-upload-limit", "down down");

    let budget = WorkBudget::discrete("changing_uploads_leaves_the_download_limit");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_max_concurrent_uploads", "5")]);
    assert_eq!(chosen(&mut settings, "Uploads at once"), "5");
    assert_eq!(chosen(&mut settings, "Downloads at once"), "3");
    settings.finish();
}

#[gpui::test]
async fn changing_downloads_leaves_the_upload_limit(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    mark_choice(&mut settings, "settings-download-limit", "up up");

    let budget = WorkBudget::discrete("changing_downloads_leaves_the_upload_limit");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_max_concurrent_downloads", "1")]);
    assert_eq!(chosen(&mut settings, "Downloads at once"), "1");
    assert_eq!(chosen(&mut settings, "Uploads at once"), "3");
    settings.finish();
}

/// The sidebar's arrow names which transfers are paused.
#[gpui::test]
async fn what_is_paused_names_its_arrow(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    let badge = |settings: &mut Settings| {
        settings.texts().into_iter().find(|text| text.ends_with(" Paused"))
    };
    assert_eq!(badge(&mut settings), None);

    settings.window.click("settings-pause-uploads");
    settings.app.settle().expect("the uploads pause");
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{2191} Paused"));

    settings.window.click("settings-pause-downloads");
    settings.app.settle().expect("the downloads pause");
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{21C5} Paused"));

    settings.window.click("settings-pause-uploads");
    settings.app.settle().expect("the uploads go on");
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{2193} Paused"));
    settings.finish();
}
