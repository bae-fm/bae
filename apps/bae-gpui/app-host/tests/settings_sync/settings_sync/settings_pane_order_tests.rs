use bae_gpui_bae_kit::LibraryHome;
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

/// The computer that keeps the library has each file, so it transfers none.
#[test]
fn a_library_kept_on_this_computer_lists_no_transfers() {
    let pages = SettingsPage::pages(&LibraryHome::ThisComputer);
    let others: Vec<_> =
        SettingsPage::ORDER.into_iter().filter(|page| *page != SettingsPage::Transfers).collect();
    assert_eq!(pages, others);
    for home in [LibraryHome::Cloud, LibraryHome::Computer("Ana’s Mac".into())] {
        assert_eq!(SettingsPage::pages(&home), SettingsPage::ORDER);
    }
}

#[test]
fn steps_pass_over_a_page_that_is_not_listed() {
    let mut navigation = SettingsNavigation::default();
    navigation.select(SettingsPage::Playback);
    navigation.step(1, &SettingsPage::pages(&LibraryHome::ThisComputer));
    assert_eq!(navigation.selected_page(), SettingsPage::Storage);
}

#[test]
fn steps_stop_at_the_ends() {
    let mut navigation = SettingsNavigation::default();
    navigation.step(isize::MAX, &SettingsPage::ORDER);
    assert_eq!(navigation.selected_page(), SettingsPage::About);
    navigation.step(isize::MIN, &SettingsPage::ORDER);
    assert_eq!(navigation.selected_page(), SettingsPage::Appearance);
}
