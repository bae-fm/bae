use bae_gpui_fake_core::FakeLibrary;
use gpui::TestAppContext;

use super::Settings;

#[gpui::test]
async fn detail_writes_finish_in_order_after_leaving(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.app.host.line.hold("set_album_head_detail");
    settings.window.click("settings-detail-more");
    settings.window.click("settings-pane-9");
    settings.window.click("settings-pane-0");
    // Leaving ended the pane, so the new one shows the stored choice.
    assert_eq!(settings.node_now("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.window.click("settings-detail-more");
    settings.window.click("settings-detail-less");
    settings.window.click("settings-pane-9");
    assert_eq!(settings.writes("set_album_head_detail"), ["More"]);

    settings.app.host.line.release("set_album_head_detail");
    settings.app.settle().expect("both writes return");
    assert_eq!(settings.writes("set_album_head_detail"), ["More", "More", "Less"]);
    settings.window.click("settings-pane-0");
    settings.app.settle().expect("the pane changes");
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.finish();
}
