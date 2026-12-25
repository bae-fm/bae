use std::rc::Rc;

use bae_gpui::GpuiLibraryAvatarMenu;
use bae_gpui_bae_kit_views::{MenuEntry, WindowAction};

use crate::test_strings::strings_in;

/// The menu's lines, a divider as "—".
fn lines(has_cloud_home: bool, is_admin: bool) -> Vec<String> {
    let nothing: WindowAction = Rc::new(|_, _| {});
    let menu = GpuiLibraryAvatarMenu {
        has_cloud_home,
        is_admin,
        can_invite: true,
        on_set_up_cloud_home: nothing.clone(),
        on_add_device: nothing.clone(),
        on_invite: nothing.clone(),
        on_playlists: nothing.clone(),
        on_history: nothing.clone(),
        on_settings: nothing,
    };
    let entries = menu.entries(&strings_in("en-US")).into_iter();
    entries
        .map(|entry| match entry {
            MenuEntry::Item(item) => item.title.to_string(),
            MenuEntry::Divider => "—".to_owned(),
            _ => panic!("the person's menu has lines and dividers"),
        })
        .collect()
}

#[test]
fn admin_with_cloud_home() {
    assert_eq!(
        lines(true, true),
        ["Add device…", "Invite someone…", "—", "Playlists", "History", "—", "Settings…",]
    );
}

#[test]
fn member_has_no_invite() {
    assert!(!lines(true, false).contains(&"Invite someone…".to_owned()));
}

#[test]
fn no_cloud_home_starts_with_setup() {
    assert_eq!(lines(false, true)[..3], ["Set up a cloud home…", "Add device…", "Invite someone…"]);
}
