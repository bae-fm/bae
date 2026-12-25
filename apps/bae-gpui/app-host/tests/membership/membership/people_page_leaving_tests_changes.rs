use std::sync::Arc;

use bae_gpui_app_host::pictures::library_with_picture;
use bae_gpui_bae_kit::{BridgeDeviceCutOff, BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::settings::people;
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    leaving_a_step,
    settings_people::{refusal, SettingsPeople, BEN_ROW, REFUSAL_LINE},
    Page,
};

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
    assert!(page.window.visual.debug_bounds("alert").is_none());
    page.window.click("settings-back");
    page.app.cx.run_until_parked();
    let texts = page.texts();
    assert!(!texts.contains(&"Your devices".to_string()), "{texts:?}");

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
    assert!(page.window.visual.debug_bounds("alert").is_none());
    page.window.click("settings-back");
    page.app.cx.run_until_parked();
    let texts = page.texts();
    assert!(!texts.contains(&"Your devices".to_string()), "{texts:?}");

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

#[gpui::test]
async fn changing_a_role_goes_on_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.app.host.line.hold("set_member_role");
    settings.window.click("person-role");
    settings.app.cx.run_until_parked();
    settings.app.select_settings_page(SettingsPage::Playback);
    settings.app.cx.run_until_parked();

    settings.app.take_work();
    settings.app.host.line.release("set_member_role");
    settings.settle();
    WorkBudget::discrete("changing_a_role_goes_on_after_the_pane_closes")
        .allow_draws(3, "the refusal and the alert opening")
        .check(&settings.app.take_work())
        .unwrap();

    settings.read_aloud();
    settings.window.accessible_node("AlertDialog", "Role change failed");
    let message = settings.window.alert_message().expect("the failure shows in an alert");
    assert!(message.contains(REFUSAL_LINE), "{message}");
    settings.finish();
}

#[gpui::test]
async fn removing_on_the_question_removes_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;
    settings.click("person-remove");
    settings.app.select_settings_page(SettingsPage::Playback);
    settings.settle();

    let budget = WorkBudget::discrete("removing_on_the_question_removes_after_the_pane_closes")
        .allow_draws(4, "the press, the release, the alert closing and the people");
    settings.interaction(budget, |window| window.click("alert-answer-0"));

    assert_eq!(settings.calls("remove_member"), [people::BEN]);
    // The question is closed, and no window says that the removal failed.
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    assert_eq!(settings.main_window().alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn picture_changes_keep_their_order(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(library_with_picture()).await;
    settings.app.host.line.hold("set_avatar");
    settings.window.click("you-picture-remove");
    settings.app.cx.run_until_parked();
    settings.app.select_settings_page(SettingsPage::Playback);
    settings.app.cx.run_until_parked();
    settings.app.select_settings_page(SettingsPage::Library);
    settings.app.cx.run_until_parked();
    settings.window.click("library-people");
    settings.app.cx.run_until_parked();
    settings.window.click("you-picture-remove");
    settings.app.cx.run_until_parked();
    assert_eq!(settings.calls("set_avatar").len(), 1, "the second change waits for the first");
    // The reopened page's own reads answer before the writes are counted.
    settings.hand_on_answers();

    settings.app.take_work();
    settings.app.host.line.release("set_avatar");
    settings.settle();
    WorkBudget::discrete("picture_changes_keep_their_order")
        .allow_draws(3, "the picture leaving, the second write's answer and the main window")
        .check(&settings.app.take_work())
        .unwrap();

    assert_eq!(settings.calls("set_avatar"), ["none", "none"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"Remove".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Save failed".to_string()), "{texts:?}");
    settings.finish();
}

/// The Settings window shows the next library while the replaced one closes, so the app's alert
/// says why.
#[gpui::test]
async fn a_role_change_failing_during_the_close_shows(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::with_library(people::library());
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    let mut settings = SettingsPeople::open_following(host).await;
    settings.click(BEN_ROW);
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.app.host.line.hold("set_member_role");
    settings.window.click("person-role");
    settings.app.cx.run_until_parked();
    // The replaced library closes once its reads have ended.
    settings.app.host.line.hold("subscribe_members_view.cancel");
    settings.app.switch_library("library-2");
    settings.app.cx.run_until_parked();
    // The next library's own reads answer before the refusal is counted.
    settings.hand_on_answers();
    assert_eq!(settings.calls("open_library").len(), 2);
    assert!(settings.calls("close_library").is_empty(), "the replaced library is still closing");

    settings.app.take_work();
    settings.app.host.line.release("set_member_role");
    settings.hand_on_answers();
    WorkBudget::discrete("a_role_change_failing_during_the_close_shows")
        .allow_draws(3, "the refusal and the alert opening")
        .check(&settings.app.take_work())
        .unwrap();

    assert_eq!(settings.calls("set_member_role"), [format!("{}, Admin", people::BEN)]);
    let texts = settings.texts();
    assert!(texts.contains(&REFUSAL_LINE.to_string()), "{texts:?}");
    settings.app.host.line.release("subscribe_members_view.cancel");
    settings.settle();
    assert_eq!(settings.calls("close_library").len(), 1);
    settings.read_aloud();
    settings.window.accessible_node("AlertDialog", "Role change failed");
    settings.finish();
}
