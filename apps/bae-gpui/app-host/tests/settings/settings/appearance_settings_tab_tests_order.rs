use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

/// Clicks the Detail choice `id`, also while the fake core holds a write.
fn choose_detail(settings: &mut Settings, id: &'static str) {
    let budget = WorkBudget::discrete("Choose a Detail");
    settings.interaction(budget, |window| window.click(id));
}

/// Clicks the pane list's row `id`, also while the fake core holds a write.
fn change_pane(settings: &mut Settings, id: &'static str) {
    let budget = WorkBudget::discrete("Change the pane");
    settings.interaction(budget, |window| window.click(id));
}

#[gpui::test]
async fn detail_writes_finish_in_order_after_leaving(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.app.host.line.hold("set_album_head_detail");
    choose_detail(&mut settings, "settings-detail-more");
    change_pane(&mut settings, "settings-pane-9");
    change_pane(&mut settings, "settings-pane-0");
    // Leaving ended the pane, so the new one shows the stored choice.
    assert_eq!(settings.node_now("RadioButton", "Less")["aria"]["toggled"], "True");
    choose_detail(&mut settings, "settings-detail-more");
    choose_detail(&mut settings, "settings-detail-less");
    change_pane(&mut settings, "settings-pane-9");
    assert_eq!(settings.writes("set_album_head_detail"), ["More"]);

    settings.app.host.line.release("set_album_head_detail");
    settings.app.settle().expect("both writes return");
    assert_eq!(settings.writes("set_album_head_detail"), ["More", "More", "Less"]);
    change_pane(&mut settings, "settings-pane-0");
    assert_eq!(settings.node("RadioButton", "Less")["aria"]["toggled"], "True");
    settings.finish();
}
