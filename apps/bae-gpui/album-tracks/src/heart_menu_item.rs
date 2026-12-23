//! The Heart line of an album's menu and of a track's menu.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{App, Window};

/// Turn the person's heart on or off.
pub type SetHearted = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Add heart, or Remove heart on an album or a track the person hearted.
pub struct HeartMenuItem {
    /// Whether the person has a heart on the album or the track.
    pub hearted: bool,
    pub set_hearted: SetHearted,
}

impl HeartMenuItem {
    pub fn entry(&self, strings: &Strings) -> MenuEntry {
        let hearted = !self.hearted;
        let title = if hearted {
            text!(strings, Localizable, "Add heart")
        } else {
            text!(strings, Localizable, "Remove heart")
        };
        let set_hearted = self.set_hearted.clone();
        MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), move |window, cx| {
            set_hearted(hearted, window, cx)
        }))
    }
}
