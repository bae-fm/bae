use bae_gpui_services::settings_navigation::{SettingsNavigation, SettingsPage};

#[test]
fn the_sidebar_reads_in_declared_order() {
    use SettingsPage::*;
    assert_eq!(
        SettingsPage::ORDER,
        [
            Appearance, Library, Playback, Transfers, Storage, Import, SaveAs, Subsonic,
            Automation, About,
        ]
    );
}

#[test]
fn settings_open_on_the_first_pane() {
    assert_eq!(SettingsNavigation::default().selected_page(), SettingsPage::ORDER[0]);
}

#[test]
fn steps_stop_at_the_ends() {
    let mut navigation = SettingsNavigation::default();
    navigation.step(isize::MAX);
    assert_eq!(navigation.selected_page(), SettingsPage::About);
    navigation.step(isize::MIN);
    assert_eq!(navigation.selected_page(), SettingsPage::Appearance);
}
