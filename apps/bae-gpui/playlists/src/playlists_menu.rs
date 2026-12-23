//! The menu of a playlist's page: the Mac's `MacPlaylistsMenu`.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuLines, WindowAction};
use gpui::Entity;

/// Shuffle, then, on the person's own playlist, edit it or delete it.
pub(crate) struct GpuiPlaylistsMenu {
    pub shuffle: WindowAction,
    /// None on a playlist someone else made, which the person cannot change.
    pub owner: Option<PlaylistOwnerActions>,
}

/// What the owner of a playlist can do to it.
#[derive(Clone)]
pub(crate) struct PlaylistOwnerActions {
    pub edit: WindowAction,
    pub delete: WindowAction,
}

impl GpuiPlaylistsMenu {
    /// The menu's lines, in the words `strings` has when the menu opens.
    pub(crate) fn lines(self, strings: Entity<Strings>) -> MenuLines {
        Rc::new(move |cx| {
            let strings = strings.read(cx);
            let item = |title: std::borrow::Cow<'_, str>, action: &WindowAction| {
                let action = action.clone();
                MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), move |window, cx| {
                    action(window, cx)
                }))
            };
            let mut entries = vec![item(text!(strings, Localizable, "Shuffle"), &self.shuffle)];
            if let Some(owner) = &self.owner {
                entries.push(item(text!(strings, Localizable, "Edit playlist…"), &owner.edit));
                entries.push(item(text!(strings, Localizable, "Delete playlist…"), &owner.delete));
            }
            entries
        })
    }
}
