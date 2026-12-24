//! A track menu's Add to playlist submenu.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, BridgePlaylistCard};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuSubmenu};
use gpui::{App, Window};

/// What a track's menu needs to offer Add to playlist, as the library's shared
/// reads last answered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackPlaylistChoices {
    /// The person's own playlists, none before the library has read them.
    pub targets: Option<Vec<BridgePlaylistCard>>,
    /// Whether the person has no playlist of their own, none before the library
    /// has read it.
    pub targets_empty: Option<bool>,
    /// Whether the person can make a playlist.
    pub can_create: bool,
}

/// Add the menu's tracks to the playlist with this id.
pub type AddToPlaylist = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Start a new playlist with the menu's tracks.
pub type NewPlaylist = Rc<dyn Fn(&mut Window, &mut App)>;

/// The person's own playlists by name, then New playlist…. No entry shows until
/// the library has read the playlists, or without a profile to make them under.
pub struct GpuiPlaylistsAddToPlaylist<'a> {
    pub choices: &'a TrackPlaylistChoices,
    pub add: AddToPlaylist,
    pub new_playlist: NewPlaylist,
}

impl GpuiPlaylistsAddToPlaylist<'_> {
    pub fn entry(&self, strings: &Strings) -> Option<MenuEntry> {
        let targets = self.choices.targets.as_ref().filter(|_| self.choices.can_create)?;
        let targets_empty = self.choices.targets_empty?;
        let mut entries: Vec<MenuEntry> = targets
            .iter()
            .map(|target| {
                let add = self.add.clone();
                let playlist = target.id.clone();
                MenuEntry::Item(GpuiMenuItem::new(target.name.clone(), move |window, cx| {
                    add(&playlist, window, cx)
                }))
            })
            .collect();
        if !targets_empty {
            entries.push(MenuEntry::Divider);
        }
        let new_playlist = self.new_playlist.clone();
        let title = text!(strings, Localizable, "New playlist…").into_owned();
        entries.push(MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
            new_playlist(window, cx)
        })));
        Some(MenuEntry::Submenu(MenuSubmenu {
            id: "add-to-playlist".into(),
            title: text!(strings, Localizable, "Add to playlist").into_owned().into(),
            entries: entries.into(),
            accessory: None,
        }))
    }
}
