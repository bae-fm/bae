use bae_gpui_bae_kit::{BridgeDeviceCutOff, BridgeError, BridgeErrorCategory};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{leaving_a_step, Page};

#[gpui::test]
async fn confirming_a_cut_off_goes_on_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    {
        let members = page.members();
        let mut replies = members.replies.lock().unwrap();
        replies.remove_device = Ok(leaving_a_step());
        replies.cut_off = Ok(BridgeDeviceCutOff::DeviceNotGone);
    }
    page.ask_to_remove_phone();
    page.window.click("alert-answer-0");
    page.settle();
    page.app.host.line.hold("confirm_device_cut_off");
    page.window.click("alert-answer-0");
    page.app.cx.run_until_parked();
    page.window.click("settings-back");
    page.app.cx.run_until_parked();

    page.app.take_work();
    page.app.host.line.release("confirm_device_cut_off");
    page.settle();
    WorkBudget::discrete("confirming_a_cut_off_goes_on_after_the_pane_closes")
        .allow_draws(3, "the refusal and the alert opening")
        .check(&page.app.take_work())
        .unwrap();

    assert_eq!(page.calls("confirm_device_cut_off"), ["2"]);
    page.read_aloud();
    page.window.accessible_node("AlertDialog", "This computer has not synced the removal yet");
    page.window.accessible_node("DefaultButton", "Retry");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn removing_a_device_asks_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.members().replies.lock().unwrap().remove_device = Ok(leaving_a_step());
    page.ask_to_remove_phone();
    page.app.host.line.hold("remove_device");
    page.window.click("alert-answer-0");
    page.app.cx.run_until_parked();
    page.window.click("settings-back");
    page.app.cx.run_until_parked();

    page.app.take_work();
    page.app.host.line.release("remove_device");
    page.settle();
    WorkBudget::discrete("removing_a_device_asks_after_the_pane_closes")
        .allow_draws(3, "the answer and the alert opening")
        .check(&page.app.take_work())
        .unwrap();

    page.read_aloud();
    page.window.accessible_node("AlertDialog", "bae will remove the device");
    page.window.accessible_node("DefaultButton", "I cut off this device");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_removal_failing_after_the_pane_closes_shows_in_the_alert(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.members().replies.lock().unwrap().remove_device =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"));
    page.ask_to_remove_phone();
    page.app.host.line.hold("remove_device");
    page.window.click("alert-answer-0");
    page.app.cx.run_until_parked();
    page.window.click("settings-back");
    page.app.cx.run_until_parked();

    page.app.host.line.release("remove_device");
    page.settle();

    page.read_aloud();
    page.window.accessible_node("AlertDialog", "Removal failed");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_removal_that_fails_on_the_page_shows_there(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.members().replies.lock().unwrap().remove_device =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure"));
    page.ask_to_remove_phone();

    page.window.click("alert-answer-0");
    page.settle();

    page.read_aloud();
    assert_eq!(page.window.alert_message(), None);
    page.window.accessible_node("Button", "Details");
    page.close_window();
    page.finish();
}
