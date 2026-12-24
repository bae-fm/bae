//! People and devices' first page.

use bae_gpui_bae_kit::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangePlace, BridgeAdminChangeState,
    BridgeAdminChanges,
};
use bae_gpui_fixtures::settings::people;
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
