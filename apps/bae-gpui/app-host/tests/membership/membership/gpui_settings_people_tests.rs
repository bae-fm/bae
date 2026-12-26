//! People and devices' first page.

use bae_gpui_bae_kit::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangePlace, BridgeAdminChangeState,
    BridgeAdminChanges, BridgeError, BridgeErrorCategory, BridgeRecordedStorage,
};
use bae_gpui_fixtures::settings::people;
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::retry_first_people_read;
use gpui::TestAppContext;

use super::{expect_centered_failure, settings_people::SettingsPeople, FAILED_READ};

#[gpui::test]
async fn first_page_shows_its_changes(_cx: &mut TestAppContext) {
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
    settings.settle();

    expect_centered_failure(&mut settings.window, "People and devices");
    let texts = settings.texts();
    for hidden in ["You", "People", "Changes from this computer"] {
        assert!(!texts.contains(&hidden.to_string()), "{hidden}: {texts:?}");
    }

    // Retry reads again, and the lists show once that read answers.
    let reads = settings.calls("subscribe_members_view").len();
    let host = settings.app.host.clone();
    settings.interaction(retry_first_people_read(), |window| {
        window.click("people-failed-retry");
        window.visual.run_until_parked();
        expect_centered_failure(window, "People and devices");
        host.libraries[0].set_members(Ok(people::household()));
    });

    assert_eq!(settings.calls("subscribe_members_view").len(), reads + 1);
    let texts = settings.texts();
    assert!(!texts.contains(&"Retry".to_string()), "{texts:?}");
    for shown in ["You", "People", "Ben", "Changes from this computer"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }

    // A read that fails once the people have been read keeps the lists, under the filled box.
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure");
    settings.app.host.libraries[0].set_members(Err(failure));
    settings.settle();
    let texts = settings.texts();
    for shown in [&format!("{FAILED_READ}."), "Retry", "You", "Ana", "People"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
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
