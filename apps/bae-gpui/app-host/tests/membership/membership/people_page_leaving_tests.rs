//! Writes left on People and devices, which go on after the person leaves it.

use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::{
    BridgeInvite, BridgeInviteEntry, BridgeInviteProgress, BridgeInviteShown, BridgeMemberAccess,
    BridgeMemberRole,
};
use bae_gpui_fixtures::settings::people;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::settings_people::{refusal, SettingsPeople, REFUSAL_LINE};

/// Releases the held call `name`, whose failure shows in the app's alert within `budget`.
fn fail_held(settings: &mut SettingsPeople, name: &str, budget: WorkBudget) -> Option<String> {
    settings.app.take_work();
    settings.app.host.line.release(name);
    settings.settle();
    budget.check(&settings.app.take_work()).unwrap();
    settings.main_window().alert_message()
}

#[gpui::test]
async fn cancelling_goes_on_after_done(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    let address = "sam@example.com";
    let invite = BridgeInvite {
        id: "invite-1".into(),
        member: "member-3".into(),
        label: Some(address.into()),
        label_initials: Some("S".into()),
        role: Some(BridgeMemberRole::Member),
        made_at: std::time::UNIX_EPOCH,
        ends_at: std::time::UNIX_EPOCH,
        access: BridgeMemberAccess::ProviderAccount { email: address.into() },
        shown: BridgeInviteShown::Code {
            code: "INVI-TE0001".into(),
            progress: BridgeInviteProgress::Waiting,
        },
        held: None,
    };
    settings.members().publish_invites(vec![BridgeInviteEntry::Open { invite }]);
    settings.settle();
    settings.click("invite-invite-1");
    settings.click("invite-cancel-invite");
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.app.host.line.hold("cancel_invite");
    settings.window.click("alert-answer-0");
    settings.app.cx.run_until_parked();
    settings.window.click("invite-done");
    settings.app.cx.run_until_parked();
    assert!(settings.window.visual.debug_bounds("sheet").is_none());

    let budget = WorkBudget::discrete("cancelling_goes_on_after_done")
        .allow_draws(3, "the refusal and the alert opening");
    settings.app.take_work();
    settings.app.host.line.release("cancel_invite");
    settings.settle();
    budget.check(&settings.app.take_work()).unwrap();

    settings.read_aloud();
    let message = settings.window.alert_message().expect("the failure shows in an alert");
    assert!(message.starts_with("Could not cancel the invite: "), "{message}");
    assert!(message.contains(REFUSAL_LINE), "{message}");
    assert_eq!(settings.calls("cancel_invite"), ["invite-1"]);
    assert_eq!(settings.calls("release_invite_screen_sync").len(), 1);
    settings.finish();
}

#[gpui::test]
async fn inviting_goes_on_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.click("people-invite");
    settings.click("invite-key-owner");
    settings.app.host.line.hold("invite_member");
    settings.window.click("invite-create");
    settings.app.cx.run_until_parked();
    assert!(!enabled(&mut settings.window, "Cancel"));
    settings.close_window();

    let budget = WorkBudget::discrete("inviting_goes_on_after_the_pane_closes")
        .allow_draws(3, "the refusal and the alert opening");
    let message = fail_held(&mut settings, "invite_member", budget);

    let message = message.expect("the failure shows in an alert");
    assert!(message.contains(REFUSAL_LINE), "{message}");
    assert_eq!(settings.calls("invite_member"), ["Member, held key, SevenDays"]);
    settings.finish();
}

#[gpui::test]
async fn renaming_goes_on_after_the_pane_closes(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    settings.members().replies.lock().unwrap().write = Err(refusal());
    settings.click("you-rename");
    settings.window.type_text("Ana Lee");
    settings.settle();
    settings.app.host.line.hold("rename_profile");
    settings.window.click("your-name-save");
    settings.app.cx.run_until_parked();
    assert!(!enabled(&mut settings.window, "Cancel"));
    settings.close_window();

    let budget = WorkBudget::discrete("renaming_goes_on_after_the_pane_closes")
        .allow_draws(3, "the refusal and where it shows");
    let message = fail_held(&mut settings, "rename_profile", budget);

    let message = message.expect("the failure shows in an alert");
    assert!(message.contains(REFUSAL_LINE), "{message}");

    assert_eq!(settings.calls("rename_profile"), ["Ana Lee"]);
    settings.finish();
}
