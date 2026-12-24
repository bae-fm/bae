use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::FakeLibrary;
use gpui::TestAppContext;

use super::Settings;

/// A write that a later choice replaced still reports its refusal.
#[gpui::test]
async fn replaced_refusal_reports_error(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    });
    let mut settings = Settings::open(library).await;
    settings.read_aloud();
    settings.app.host.line.hold("set_album_head_detail");
    settings.window.click("settings-detail-more");
    settings.window.click("settings-detail-less");
    settings.app.host.line.release("set_album_head_detail");
    settings.app.settle().expect("both writes return");

    assert_eq!(settings.writes("set_album_head_detail"), ["More", "Less"]);
    assert!(settings.window.alert_message().is_some());
    settings.finish();
}
