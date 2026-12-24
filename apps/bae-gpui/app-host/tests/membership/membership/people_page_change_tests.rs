use bae_gpui_bae_kit::{BridgeDeviceCutOff, BridgeDeviceRemoval};
use bae_gpui_fixtures::settings::{devices::library_with_removed_devices, people};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{leaving_a_step, settings_people::SettingsPeople, Page};

#[gpui::test]
async fn save_renames_the_person(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.window.click("you-rename");
    settings.settle();
    settings.window.type_text("Ana Lee");
    settings.settle();

    let budget = WorkBudget::discrete("save_renames_the_person")
        .allow_draws(5, "the press, the release, the sheet closing, the name and the main window");
    settings.interaction(budget, |window| window.click("your-name-save"));

    assert_eq!(settings.calls("rename_profile"), ["Ana Lee"]);
    let texts = settings.texts();
    assert!(texts.contains(&"Ana Lee".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Save".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn remove_device_asks_first(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("device-more-2");
    page.settle();

    let budget = WorkBudget::discrete("remove_device_asks_first")
        .allow_draws(3, "the press, the release and the alert opening");
    page.interaction(budget, |window| window.click("menu-line-0"));

    assert!(page.calls("remove_device").is_empty());
    page.read_aloud();
    assert_eq!(
        page.window.accessible_node("AlertDialog", "Remove Phone?")["aria"]["role"],
        "AlertDialog"
    );
    assert_eq!(
        page.window.alert_message().as_deref(),
        Some("The device loses access to the library.")
    );
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn remove_on_the_question_removes_the_device(_cx: &mut TestAppContext) {
    let mut page = Page::open_on(library_with_removed_devices()).await;
    page.ask_to_remove_phone();

    let budget = WorkBudget::discrete("remove_on_the_question_removes_the_device")
        .allow_draws(4, "the press, the release, the removal starting and the device leaving");
    page.interaction(budget, |window| window.click("alert-answer-0"));

    assert_eq!(page.calls("remove_device"), ["2"]);
    let texts = page.texts();
    assert!(!texts.contains(&"Phone".to_string()), "{texts:?}");
    assert!(texts.contains(&"Removed devices (2)".to_string()), "{texts:?}");
    page.read_aloud();
    assert_eq!(page.window.alert_message(), None);
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_removal_with_s3_asks_for_no_step(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.members().replies.lock().unwrap().remove_device =
        Ok(BridgeDeviceRemoval { instruction: None, offers_cut_off: false });
    page.ask_to_remove_phone();

    page.window.click("alert-answer-0");
    page.settle();

    assert_eq!(page.calls("remove_device"), ["2"]);
    page.read_aloud();
    assert_eq!(page.window.alert_message(), None);
    page.close_window();
    page.finish();
}

/// Removes Phone and says that it was cut off, which answers `answer`.
async fn cut_off_refused(answer: BridgeDeviceCutOff) -> Page {
    let mut page = Page::open().await;
    {
        let members = page.members();
        let mut replies = members.replies.lock().unwrap();
        replies.remove_device = Ok(leaving_a_step());
        replies.cut_off = Ok(answer);
    }
    page.ask_to_remove_phone();
    page.window.click("alert-answer-0");
    page.settle();
    page.window.click("alert-answer-0");
    page.settle();
    page
}

#[gpui::test]
async fn retry_confirms_again_after_a_running_request(_cx: &mut TestAppContext) {
    let mut page = cut_off_refused(BridgeDeviceCutOff::ProviderRequestRunning).await;
    page.read_aloud();
    page.window.accessible_node("AlertDialog", "This computer is still syncing with the cloud");

    let budget = WorkBudget::discrete("retry_confirms_again_after_a_running_request")
        .allow_draws(4, "the press, the release, the alert closing and the next refusal");
    page.interaction(budget, |window| window.click("alert-answer-0"));

    assert_eq!(page.calls("confirm_device_cut_off"), ["2", "2"]);
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn retry_confirms_again_before_the_removal_has_synced(_cx: &mut TestAppContext) {
    let mut page = cut_off_refused(BridgeDeviceCutOff::DeviceNotGone).await;
    page.read_aloud();
    page.window.accessible_node("AlertDialog", "This computer has not synced the removal yet");

    let budget = WorkBudget::discrete("retry_confirms_again_before_the_removal_has_synced")
        .allow_draws(4, "the press, the release, the alert closing and the next refusal");
    page.interaction(budget, |window| window.click("alert-answer-0"));

    assert_eq!(page.calls("confirm_device_cut_off"), ["2", "2"]);
    page.close_window();
    page.finish();
}
