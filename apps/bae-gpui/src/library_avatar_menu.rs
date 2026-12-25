//! The lines of the person's menu.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, WindowAction};

/// The lines of the person's menu: *Set up a cloud home…* first while the library has none,
/// *Add device…* and, for an admin, *Invite someone…*, then *Playlists* and *History*, then
/// *Settings…*. *Invite someone…* is disabled without `on_invite`.
pub struct GpuiLibraryAvatarMenu {
    pub has_cloud_home: bool,
    pub is_admin: bool,
    pub on_set_up_cloud_home: WindowAction,
    pub on_add_device: WindowAction,
    pub on_invite: Option<WindowAction>,
    pub on_playlists: WindowAction,
    pub on_history: WindowAction,
    pub on_settings: WindowAction,
}

impl GpuiLibraryAvatarMenu {
    pub fn entries(self, strings: &Strings) -> Vec<MenuEntry> {
        let item = |title: Cow<'_, str>, choose: WindowAction| {
            GpuiMenuItem::new(title.into_owned(), move |window, cx| choose(window, cx))
        };
        let line = |title: Cow<'_, str>, choose| MenuEntry::Item(item(title, choose));
        let set_up = (!self.has_cloud_home).then(|| {
            line(text!(strings, Localizable, "Set up a cloud home…"), self.on_set_up_cloud_home)
        });
        let invite = self.is_admin.then(|| {
            let title = text!(strings, Localizable, "Invite someone…");
            match self.on_invite {
                Some(invite) => line(title, invite),
                None => MenuEntry::Item(item(title, Rc::new(|_, _| {})).enabled(false)),
            }
        });
        set_up
            .into_iter()
            .chain([line(text!(strings, Localizable, "Add device…"), self.on_add_device)])
            .chain(invite)
            .chain([
                MenuEntry::Divider,
                line(text!(strings, Localizable, "Playlists"), self.on_playlists),
                line(text!(strings, Localizable, "History"), self.on_history),
                MenuEntry::Divider,
                line(text!(strings, Localizable, "Settings…"), self.on_settings),
            ])
            .collect()
    }
}
