use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

/// Clicks `id`, also while the fake core holds a write, under a budget named `step`.
fn click_held(settings: &mut Settings, step: &'static str, id: &'static str) {
    settings.interaction(WorkBudget::discrete(step), |window| window.click(id));
}

#[gpui::test]
async fn detail_writes_finish_in_order_after_leaving(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.app.host.line.hold("set_album_head_detail");
    let (choose, leave) = ("Choose a Detail", "Change the pane");
    click_held(&mut settings, choose, "settings-detail-more");
    click_held(&mut settings, leave, "settings-pane-9");
    click_held(&mut settings, leave, "settings-pane-0");
    // Leaving ended the pane, so the new one shows the stored choice.
    assert_eq!(settings.node_now("RadioButton", "Less")["aria"]["toggled"], "True");
    click_held(&mut settings, choose, "settings-detail-more");
    click_held(&mut settings, choose, "settings-detail-less");
    click_held(&mut settings, leave, "settings-pane-9");
    assert_eq!(settings.writes("set_album_head_detail"), ["More"]);

    settings.app.host.line.release("set_album_head_detail");
    settings.app.settle().expect("both writes return");
    assert_eq!(settings.writes("set_album_head_detail"), ["More", "More", "Less"]);
    click_held(&mut settings, leave, "settings-pane-0");
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.finish();
}
