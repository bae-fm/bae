use bae_gpui_app_host::{
    component_window::enabled,
    pictures::{library_with_picture, png},
};
use bae_gpui_bae_kit::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangePlace, BridgeAdminChangeState,
    BridgeAdminChanges, BridgeDeviceCutOff, BridgeInviteEntry, BridgeMemberRole,
    BridgeRefusedInvite, BridgeSharingRefusal,
};
use bae_gpui_fixtures::settings::{devices::library_with_removed_devices, people};
use bae_gpui_services::file_panels::FilePanelError;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    leaving_a_step,
    settings_people::{library_taking_a_picture, refusal, SettingsPeople, REFUSAL_LINE},
    Page,
};

#[gpui::test]
async fn change_opens_the_rename_sheet(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;

    let budget = WorkBudget::discrete("change_opens_the_rename_sheet")
        .allow_draws(3, "the press, the release and the sheet");
    settings.interaction(budget, |window| window.click("you-rename"));

    let texts = settings.texts();
    let about = "Everyone in the library sees this name.".to_string();
    assert!(texts.contains(&about), "{texts:?}");
    settings.finish();
}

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

/// Spec, §5.3: a blank name is refused.
#[gpui::test]
async fn a_blank_name_keeps_save_off(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.click("you-rename");

    let budget = WorkBudget::discrete("a_blank_name_keeps_save_off")
        .allow_draws(3, "each typed space draws the field, and the first turns Save off");
    settings.interaction(budget, |window| window.type_text("  "));

    assert!(!enabled(&mut settings.window, "Save"));
    settings.click("your-name-save");
    assert!(settings.calls("rename_profile").is_empty());
    assert!(settings.texts().contains(&"Save".to_string()), "the sheet stays");
    settings.finish();
}

#[gpui::test]
async fn a_failed_rename_keeps_the_name_for_a_second_try(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.click("you-rename");
    settings.window.type_text("Ana Lee");
    settings.settle();
    settings.click("your-name-save");
    let texts = settings.texts();
    for shown in ["Save failed", "Try saving again.", "Details"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.read_aloud();
    assert_eq!(settings.window.accessible_node("TextInput", "Name")["aria"]["value"], "Ana Lee");
    settings.members().replies.lock().unwrap().write = Ok(());

    let budget = WorkBudget::discrete("a_failed_rename_keeps_the_name_for_a_second_try")
        .allow_draws(5, "the press, the release, the sheet closing, the name and the main window");
    settings.interaction(budget, |window| window.click("your-name-save"));

    assert_eq!(settings.calls("rename_profile"), ["Ana Lee", "Ana Lee"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"Save failed".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn everyone_shares_the_plays(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    let texts = settings.texts();
    assert!(texts.contains(&"Only me".to_string()), "{texts:?}");
    settings.click("you-history");
    settings.window.shortcut("down");
    settings.settle();

    settings.app.host.line.hold("set_history_sharing");
    let budget = WorkBudget::discrete("everyone_shares_the_plays, the press")
        .allow_draws(3, "the key, the menu closing and the choice");
    settings.interaction(budget, |window| window.shortcut("enter"));

    let texts = settings.texts();
    assert!(texts.contains(&"Everyone".to_string()), "while the write runs: {texts:?}");
    assert!(!texts.contains(&"Only me".to_string()), "while the write runs: {texts:?}");
    settings.app.take_work();
    settings.app.host.line.release("set_history_sharing");
    settings.settle();
    WorkBudget::discrete("everyone_shares_the_plays")
        .allow_draws(3, "the write's answer, the new choice and the main window")
        .check(&settings.app.take_work())
        .unwrap();

    assert_eq!(settings.calls("set_history_sharing"), ["Household"]);
    assert!(settings.texts().contains(&"Everyone".to_string()));
    settings.finish();
}

#[gpui::test]
async fn choosing_a_picture_sends_it(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(library_taking_a_picture()).await;
    let budget = WorkBudget::discrete("choosing_a_picture_sends_it, the press");
    settings.interaction(budget, |window| window.click("you-picture-choose"));
    assert!(settings.picker_is_open());
    assert!(settings.calls("set_avatar").is_empty());

    settings.app.take_work();
    settings.answer_picker(Ok(Some(png())));
    settings.settle();
    WorkBudget::discrete("choosing_a_picture_sends_it, the answer")
        .allow_draws(
            6,
            "the write starting, its answer, and the people and the picture in each window",
        )
        .check(&settings.app.take_work())
        .unwrap();

    assert_eq!(settings.calls("set_avatar"), ["picture"]);
    let texts = settings.texts();
    assert!(texts.contains(&"Remove".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_picture_that_cannot_be_read_says_why(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.click("you-picture-choose");

    settings.app.take_work();
    settings.answer_picker(Err(FilePanelError::ReadPicture("Fixture failure".into())));
    settings.settle();
    WorkBudget::discrete("a_picture_that_cannot_be_read_says_why")
        .allow_draws(2, "the notice")
        .check(&settings.app.take_work())
        .unwrap();

    assert!(settings.calls("set_avatar").is_empty());
    let texts = settings.texts();
    assert!(texts.contains(&"bae could not read the picture.".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_picture_picked_during_another_change_leaves_the_controls_off(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(library_taking_a_picture()).await;
    settings.click("you-picture-choose");
    settings.app.host.line.hold("set_history_sharing");
    settings.click("you-history");
    settings.window.shortcut("down");
    settings.settle();
    settings.window.shortcut("enter");
    settings.app.cx.run_until_parked();

    settings.answer_picker(Ok(Some(png())));
    settings.app.cx.run_until_parked();
    assert_eq!(settings.calls("set_avatar"), ["picture"]);
    settings.window.click("you-picture-choose");
    settings.app.cx.run_until_parked();

    assert!(!settings.picker_is_open(), "the sharing write still runs");
    settings.app.host.line.release("set_history_sharing");
    settings.settle();
    settings.finish();
}

#[gpui::test]
async fn a_failed_picture_removal_says_so_on_the_page(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(library_with_picture()).await;
    settings.members().replies.lock().unwrap().write = Err(refusal());

    let budget = WorkBudget::discrete("a_failed_picture_removal_says_so_on_the_page")
        .allow_draws(4, "the press, the release, the write starting and its failure");
    settings.interaction(budget, |window| window.click("you-picture-remove"));

    assert_eq!(settings.calls("set_avatar"), ["none"]);
    let texts = settings.texts();
    assert!(texts.contains(&REFUSAL_LINE.to_string()), "{texts:?}");
    assert!(texts.contains(&"Remove".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn make_admin_changes_the_role(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;

    let why = "the press, the release, the button off, the person, the people and the main window";
    let budget = WorkBudget::discrete("make_admin_changes_the_role").allow_draws(6, why);
    settings.interaction(budget, |window| window.click("person-role"));

    assert_eq!(settings.calls("set_member_role"), [format!("{}, Admin", people::BEN)]);
    assert!(settings.texts().contains(&"Make member".to_string()));
    settings.finish();
}

#[gpui::test]
async fn remove_person_asks_first(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library_with_keys()).await;

    let budget = WorkBudget::discrete("remove_person_asks_first")
        .allow_draws(3, "the press, the release and the alert opening");
    settings.interaction(budget, |window| window.click("person-remove"));

    assert!(settings.calls("remove_member").is_empty());
    settings.read_aloud();
    settings.window.accessible_node("AlertDialog", "Remove Ben?");
    let message = settings.window.alert_message().expect("the question says what goes");
    assert!(message.contains("AKIA4EXAMPLEBEN"), "{message}");
    settings.finish();
}

#[gpui::test]
async fn remove_on_the_question_removes_the_person(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;
    settings.click("person-remove");

    let why = "the press, the release, the page, the person, the people and the main window";
    let budget =
        WorkBudget::discrete("remove_on_the_question_removes_the_person").allow_draws(6, why);
    settings.interaction(budget, |window| window.click("alert-answer-0"));

    assert_eq!(settings.calls("remove_member"), [people::BEN]);
    let texts = settings.texts();
    assert!(texts.contains(&"Invite…".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Ben".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_lost_admin_role_takes_the_person_pages_changes(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;
    let mut view = people::household();
    view.own.as_mut().expect("Ana is here").membership.role = BridgeMemberRole::Member;
    let ben = &mut view.others[0].membership;
    ben.can_remove = false;
    ben.role_change = ben.role_change.take().map(|mut change| {
        change.enabled = false;
        change
    });

    let ben = view.others[0].clone();
    settings.app.host.libraries[0].set_members(Ok(view));
    settings.members().publish_member(people::BEN, Some(ben));
    settings.settle();

    let texts = settings.texts();
    assert!(!texts.contains(&"Remove from library…".to_string()), "{texts:?}");
    settings.click("person-role");
    assert!(settings.calls("set_member_role").is_empty());
    settings.finish();
}

#[gpui::test]
async fn dismiss_acknowledges_the_change(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    let change = BridgeAdminChange {
        operation: 12,
        change: BridgeAdminChangeKind::RemoveDevice { device: 2, name: Some("Phone".into()) },
        state: BridgeAdminChangeState::Done,
    };
    let changes = BridgeAdminChanges { changes: vec![change], any: true };
    settings.members().publish_admin_changes(BridgeAdminChangePlace::Members, changes);
    settings.settle();
    let texts = settings.texts();
    assert!(texts.contains(&"Changes from this computer".to_string()), "{texts:?}");

    let budget = WorkBudget::discrete("dismiss_acknowledges_the_change")
        .allow_draws(5, "the press, the release, Dismiss off, the answer and the change leaving");
    settings.interaction(budget, |window| window.click("admin-change-dismiss-12"));

    assert_eq!(settings.calls("acknowledge_admin_change"), ["12"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"Changes from this computer".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn dismiss_takes_the_refused_invite_out(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    let refused = BridgeRefusedInvite {
        operation: 7,
        address: "dan@example.com".into(),
        address_initials: "D".into(),
        refusal: BridgeSharingRefusal::InvalidAddress,
        reason_key: "core.invite.refused.invalid_address".into(),
    };
    settings.members().publish_invites(vec![BridgeInviteEntry::Refused { refused }]);
    settings.settle();
    let texts = settings.texts();
    assert!(texts.contains(&"dan@example.com".to_string()), "{texts:?}");
    assert!(texts.iter().any(|text| text.starts_with("Could not invite: ")), "{texts:?}");

    let budget = WorkBudget::discrete("dismiss_takes_the_refused_invite_out")
        .allow_draws(5, "the press, the release, Dismiss off, the answer and the row leaving");
    settings.interaction(budget, |window| window.click("refused-dismiss-7"));

    assert_eq!(settings.calls("dismiss_refused_invite"), ["7"]);
    let texts = settings.texts();
    assert!(!texts.contains(&"dan@example.com".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Dismiss".to_string()), "{texts:?}");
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

/// The fake core's reply to a removal leaves no step, as a removal on S3 does, so no alert follows.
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
