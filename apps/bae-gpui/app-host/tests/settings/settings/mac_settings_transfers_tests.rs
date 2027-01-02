use bae_gpui_bae_kit::{BridgeError, BridgeQueueWait, BridgeTransferWait};
use bae_gpui_fake_core::{FakeLibrary, RecordedCall};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

async fn transfers() -> Settings {
    pane_over(FakeLibrary::new("library-1")).await
}

/// The Transfers pane over `library`, whose uploads the person paused.
async fn uploads_paused(mut library: FakeLibrary) -> Settings {
    library.seed.as_mut().expect("the fake library has a seed").uploads_paused = true;
    pane_over(library).await
}

async fn pane_over(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.show_page("settings-pane-3");
    settings
}

/// The arrow and the word the sidebar marks paused transfers with.
fn badge(settings: &mut Settings) -> Option<String> {
    settings.texts().into_iter().find(|text| text.ends_with(" Paused"))
}

#[gpui::test]
async fn download_pause_shows_only_once_read(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("library-1");
    library.answer_download_counts(Err(BridgeError::internal("The queue cannot be read yet")));
    let mut settings = pane_over(library).await;
    let painted = settings.window.painted_semantics();
    let switches = painted
        .into_iter()
        .filter(|(semantics, _)| semantics.native == "Switch")
        .filter_map(|(semantics, _)| semantics.label)
        .collect::<Vec<_>>();
    assert_eq!(switches, ["Pause uploads"]);

    settings.app.host.libraries[0].answer_download_counts(Ok(Some(BridgeQueueWait::Transfer {
        wait: BridgeTransferWait::Paused,
    })));
    settings.app.settle().expect("core says the downloads are paused");
    assert!(settings.switched_on("Pause downloads"));
    settings.node("Tab", "Transfers, Downloads paused");
    settings.finish();
}

#[gpui::test]
async fn pausing_uploads_shows_the_uploads_badge(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    assert_eq!(badge(&mut settings), None);

    let budget = WorkBudget::discrete("pausing_uploads_shows_the_uploads_badge")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-pause-uploads"));
    assert_eq!(calls, [RecordedCall::new("set_sync_paused", "true")]);
    assert!(settings.switched_on("Pause uploads"));
    assert!(!settings.switched_on("Pause downloads"));
    settings.node("Tab", "Transfers, Uploads paused");
    settings.finish();
}

#[gpui::test]
async fn pausing_downloads_shows_the_downloads_badge(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("library-1");
    library.answer_downloads(|answers| answers.pause = Some(Ok(())));
    let mut settings = pane_over(library).await;

    let budget = WorkBudget::discrete("pausing_downloads_shows_the_downloads_badge")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-pause-downloads"));
    assert_eq!(calls, [RecordedCall::new("set_downloads_paused", "true")]);
    assert!(settings.switched_on("Pause downloads"));
    assert!(!settings.switched_on("Pause uploads"));
    settings.node("Tab", "Transfers, Downloads paused");
    settings.finish();
}

#[gpui::test]
async fn changing_uploads_leaves_the_download_limit(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    settings.mark_choice("settings-upload-limit", "down down");

    let budget = WorkBudget::discrete("changing_uploads_leaves_the_download_limit");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_max_concurrent_uploads", "5")]);
    assert_eq!(settings.chosen("Uploads at once"), "5");
    assert_eq!(settings.chosen("Downloads at once"), "3");
    settings.finish();
}

#[gpui::test]
async fn changing_downloads_leaves_the_upload_limit(_cx: &mut TestAppContext) {
    let mut settings = transfers().await;
    settings.mark_choice("settings-download-limit", "up up");

    let budget = WorkBudget::discrete("changing_downloads_leaves_the_upload_limit");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_max_concurrent_downloads", "1")]);
    assert_eq!(settings.chosen("Downloads at once"), "1");
    assert_eq!(settings.chosen("Uploads at once"), "3");
    settings.finish();
}

/// The sidebar's arrow names which transfers are paused.
#[gpui::test]
async fn what_is_paused_names_its_arrow(_cx: &mut TestAppContext) {
    let mut settings = uploads_paused(FakeLibrary::new("library-1")).await;
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{2191} Paused"));

    settings.app.host.libraries[0].answer_download_counts(Ok(Some(BridgeQueueWait::Transfer {
        wait: BridgeTransferWait::Paused,
    })));
    settings.app.settle().expect("core says the downloads are paused");
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{21C5} Paused"));
    settings.finish();
}

#[gpui::test]
async fn resuming_uploads_leaves_the_downloads_badge(_cx: &mut TestAppContext) {
    let library = FakeLibrary::new("library-1");
    library.answer_download_counts(Ok(Some(BridgeQueueWait::Transfer {
        wait: BridgeTransferWait::Paused,
    })));
    let mut settings = uploads_paused(library).await;

    let budget = WorkBudget::discrete("resuming_uploads_leaves_the_downloads_badge")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-pause-uploads"));
    assert_eq!(calls, [RecordedCall::new("set_sync_paused", "false")]);
    assert!(!settings.switched_on("Pause uploads"));
    assert!(settings.switched_on("Pause downloads"));
    assert_eq!(badge(&mut settings).as_deref(), Some("\u{2193} Paused"));
    settings.finish();
}
