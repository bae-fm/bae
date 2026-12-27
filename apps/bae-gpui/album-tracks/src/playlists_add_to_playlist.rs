//! A track menu's Add to playlist submenu.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, text, BridgeCanCreatePlaylist, BridgePlaylistCard,
};
use bae_gpui_bae_kit_services::LibraryProjectionState;
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuSubmenu};
use gpui::{App, Window};

/// What a track's menu can offer of Add to playlist, as the library's shared
/// reads last answered.
#[derive(Clone, Debug, PartialEq)]
pub enum TrackPlaylistChoices {
    /// Nothing: the person can't make playlists, or the reads haven't
    /// answered.
    NotOffered,
    /// A read failed before it answered, with this error.
    Unread(DisplayError),
    Offered {
        /// The person's own playlists.
        targets: Vec<BridgePlaylistCard>,
        /// Whether the person has no playlist of their own.
        targets_empty: bool,
    },
}

impl TrackPlaylistChoices {
    /// The choices that the reads of the person's playlists, of whether they
    /// have none and of whether they can make one give. A read that fails
    /// after it answered keeps its last answer.
    pub fn read(
        targets: &LibraryProjectionState<Vec<BridgePlaylistCard>>,
        targets_empty: &LibraryProjectionState<bool>,
        permission: &LibraryProjectionState<BridgeCanCreatePlaylist>,
    ) -> Self {
        fn failure<V>(read: &LibraryProjectionState<V>) -> Option<&DisplayError> {
            read.answer().is_none().then(|| read.error()).flatten()
        }
        let can_create = permission.answer().flatten().map(|permission| permission.can_create);
        if can_create == Some(false) {
            return Self::NotOffered;
        }
        match (can_create, targets.answer().flatten(), targets_empty.answer().flatten()) {
            (Some(true), Some(targets), Some(&targets_empty)) => {
                Self::Offered { targets: targets.clone(), targets_empty }
            }
            _ => failure(targets)
                .or_else(|| failure(targets_empty))
                .or_else(|| failure(permission))
                .map_or(Self::NotOffered, |error| Self::Unread(error.clone())),
        }
    }
}

/// Add the menu's tracks to the playlist with this id.
pub type AddToPlaylist = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Start a new playlist with the menu's tracks.
pub type NewPlaylist = Rc<dyn Fn(&mut Window, &mut App)>;

/// Show why the reads failed.
pub type ShowReadFailure = Rc<dyn Fn(&DisplayError, &mut Window, &mut App)>;

/// The person's own playlists by name, then New playlist…. No entry shows until
/// the library has read the playlists, or without a profile to make them under.
/// After a read that failed before it answered, the submenu says so, with
/// Details…, which shows why.
pub struct GpuiPlaylistsAddToPlaylist<'a> {
    pub choices: &'a TrackPlaylistChoices,
    pub add: AddToPlaylist,
    pub new_playlist: NewPlaylist,
    pub show_details: ShowReadFailure,
}

impl GpuiPlaylistsAddToPlaylist<'_> {
    pub fn entry(&self, strings: &Strings) -> Option<MenuEntry> {
        let entries = match self.choices {
            TrackPlaylistChoices::NotOffered => return None,
            TrackPlaylistChoices::Unread(error) => self.unread(error, strings),
            TrackPlaylistChoices::Offered { targets, targets_empty } => {
                self.playlists(targets, *targets_empty, strings)
            }
        };
        Some(MenuEntry::Submenu(MenuSubmenu {
            id: "add-to-playlist".into(),
            title: text!(strings, Localizable, "Add to playlist").into_owned().into(),
            entries: entries.into(),
            accessory: None,
            opened: None,
        }))
    }

    /// That the library could not be read, then Details….
    fn unread(&self, error: &DisplayError, strings: &Strings) -> Vec<MenuEntry> {
        let words = text!(strings, Localizable, "Could not read your library").into_owned();
        let show_details = self.show_details.clone();
        let error = error.clone();
        let title = text!(strings, Localizable, "Details…").into_owned();
        vec![
            MenuEntry::Note(words.into()),
            MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                show_details(&error, window, cx)
            })),
        ]
    }

    /// Each playlist of `targets`, then New playlist….
    fn playlists(
        &self,
        targets: &[BridgePlaylistCard],
        targets_empty: bool,
        strings: &Strings,
    ) -> Vec<MenuEntry> {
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
        entries
    }
}
