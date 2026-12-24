use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::FakeLibrary;
use gpui::TestAppContext;

use super::Settings;

/// The Settings window used last shows the app's error over itself.
#[gpui::test]
async fn an_error_reported_to_the_settings_window_opens_its_alert(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });
    let mut settings = Settings::open(library).await;
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);

    settings.window.click("settings-detail-more");
    settings.app.settle().expect("the refused write returns");
    assert!(settings.window.alert_message().is_some());
    settings.finish();
}
