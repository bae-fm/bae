//! People and devices' first page.

use bae_gpui_bae_kit::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangePlace, BridgeAdminChangeState,
    BridgeAdminChanges, BridgeError, BridgeErrorCategory, BridgeRecordedStorage,
};
use bae_gpui_fixtures::settings::people;
use bae_gpui_services::settings_navigation::SettingsPage;
use gpui::TestAppContext;

use super::settings_people::SettingsPeople;

#[gpui::test]
async fn first_page_shows_its_changes_once_the_open_person_has_left(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open_ben(people::library()).await;
    let change = BridgeAdminChange {
        operation: 1,
        change: BridgeAdminChangeKind::RemoveMember {
            member: people::BEN.into(),
            member_name: Some("Ben".into()),
        },
        state: BridgeAdminChangeState::Waiting,
    };
    let changes = BridgeAdminChanges { changes: vec![change], any: true };
    settings.members().publish_admin_changes(BridgeAdminChangePlace::Members, changes);
    let mut view = people::household();
    view.others.clear();
    view.members = 1;
    view.devices = 2;

    settings.app.host.libraries[0].set_members(Ok(view));
    settings.members().publish_member(people::BEN, None);
    settings.settle();

    let texts = settings.texts();
    assert!(texts.contains(&"Remove Ben".to_string()), "{texts:?}");
    assert!(texts.contains(&"Invite…".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_people_shows_on_the_reopened_page(_cx: &mut TestAppContext) {
    let library = people::library();
    library
        .set_members(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure")));
    let mut settings = SettingsPeople::open(library).await;
    settings.app.select_settings_page(SettingsPage::Playback);
    settings.settle();
    settings.app.select_settings_page(SettingsPage::Library);
    settings.settle();

    settings.click("library-people");

    let texts = settings.texts();
    assert!(texts.contains(&"Retry".to_string()), "{texts:?}");
    assert!(!texts.contains(&"People".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn invite_with_no_recorded_storage_says_something_went_wrong(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(people::library()).await;
    let nowhere = BridgeRecordedStorage { location: None, access: None };
    settings.app.host.opened_settings().publish_recorded_storage(nowhere);
    settings.settle();

    settings.click("people-invite");

    let texts = settings.texts();
    assert!(texts.contains(&"Something went wrong.".to_string()), "{texts:?}");
    settings.finish();
}
