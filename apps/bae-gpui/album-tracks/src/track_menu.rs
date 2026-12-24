//! A track row's menu.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, text, BridgeStars, BridgeTrackRating,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, WindowAction};
use gpui::{App, Window};

use crate::{GpuiPlaylistsAddToPlaylist, HeartMenuItem, RateMenu, TrackPlaylistChoices};

/// A list's own menu line, which takes the track out of the playlist the
/// person owns or out of the queue, with what does it.
#[derive(Clone)]
pub enum TrackRemoval {
    FromPlaylist(WindowAction),
    FromQueue(WindowAction),
}

/// What a person picks from a track's menu. Whoever opened the menu knows which
/// tracks it acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrackCommand {
    Play,
    PlayNext,
    AddToQueue,
    Rate(Option<BridgeStars>),
    SetHearted(bool),
    AddToPlaylist(String),
    NewPlaylist,
    /// Why the playlists could not be read.
    ShowReadFailure(DisplayError),
    Credits,
    SaveAs,
    GoToAlbum,
}

pub type ChooseTrackCommand = Rc<dyn Fn(TrackCommand, &mut Window, &mut App)>;

/// The tracks a menu acts on.
#[derive(Clone)]
pub enum MenuTracks {
    /// Several picked tracks: this many.
    Picked(usize),
    /// The row's track alone.
    One {
        /// False for the playing track, whose menu has no Play.
        play: bool,
        /// The track's rating under the library's rating system.
        rating: BridgeTrackRating,
        /// False on the album page, which shows the album.
        go_to_album: bool,
        /// What takes the track out of the list, where the person can.
        removal: Option<TrackRemoval>,
    },
}

/// The menu of one track, or of several picked tracks, which plays, queues and
/// adds them to a playlist; the menu of one track also rates it, opens its
/// credits and saves it.
pub struct TrackMenu<'a> {
    pub tracks: MenuTracks,
    pub playlists: &'a TrackPlaylistChoices,
    pub choose: ChooseTrackCommand,
}

impl TrackMenu<'_> {
    pub fn entries(&self, strings: &Strings) -> Vec<MenuEntry> {
        let item = |title: std::borrow::Cow<'_, str>, command: TrackCommand| {
            let choose = self.choose.clone();
            MenuEntry::Item(GpuiMenuItem::new(title.into_owned(), move |window, cx| {
                choose(command.clone(), window, cx)
            }))
        };
        let playlists = {
            let add = self.choose.clone();
            let new_playlist = self.choose.clone();
            let show_details = self.choose.clone();
            GpuiPlaylistsAddToPlaylist {
                choices: self.playlists,
                add: Rc::new(move |playlist, window, cx| {
                    add(TrackCommand::AddToPlaylist(playlist.to_owned()), window, cx)
                }),
                new_playlist: Rc::new(move |window, cx| {
                    new_playlist(TrackCommand::NewPlaylist, window, cx)
                }),
                show_details: Rc::new(move |error, window, cx| {
                    show_details(TrackCommand::ShowReadFailure(error.clone()), window, cx)
                }),
            }
            .entry(strings)
        };
        match &self.tracks {
            &MenuTracks::Picked(count) => {
                let play = text!(strings, Localizable, "Play %lld tracks", count as i64);
                let mut entries = vec![
                    item(play, TrackCommand::Play),
                    item(text!(strings, Localizable, "Play next"), TrackCommand::PlayNext),
                    item(text!(strings, Localizable, "Add to queue"), TrackCommand::AddToQueue),
                ];
                if let Some(playlists) = playlists {
                    entries.push(MenuEntry::Divider);
                    entries.push(playlists);
                }
                entries
            }
            MenuTracks::One { play, rating, go_to_album, removal } => {
                let mut entries = Vec::new();
                if *play {
                    entries.push(item(text!(strings, Localizable, "Play"), TrackCommand::Play));
                }
                entries
                    .push(item(text!(strings, Localizable, "Play next"), TrackCommand::PlayNext));
                entries.push(item(
                    text!(strings, Localizable, "Add to queue"),
                    TrackCommand::AddToQueue,
                ));
                entries.push(MenuEntry::Divider);
                entries.extend(self.rating_entry(*rating, strings));
                entries.extend(playlists);
                entries.push(item(text!(strings, Localizable, "Credits"), TrackCommand::Credits));
                entries.push(item(text!(strings, Localizable, "Save as…"), TrackCommand::SaveAs));
                if *go_to_album {
                    entries.push(MenuEntry::Divider);
                    let title = text!(strings, Localizable, "Go to album");
                    entries.push(item(title, TrackCommand::GoToAlbum));
                }
                if let Some(removal) = removal {
                    let (title, remove) = match removal {
                        TrackRemoval::FromPlaylist(remove) => {
                            (text!(strings, Localizable, "Remove from playlist"), remove)
                        }
                        TrackRemoval::FromQueue(remove) => {
                            (text!(strings, Localizable, "Remove from queue"), remove)
                        }
                    };
                    let remove = remove.clone();
                    entries.push(MenuEntry::Divider);
                    entries.push(MenuEntry::Item(GpuiMenuItem::new(
                        title.into_owned(),
                        move |window, cx| remove(window, cx),
                    )));
                }
                entries
            }
        }
    }

    /// Rate under stars, Add heart or Remove heart under heart, and no entry
    /// where the library shows no rating.
    fn rating_entry(&self, rating: BridgeTrackRating, strings: &Strings) -> Option<MenuEntry> {
        let choose = self.choose.clone();
        match rating {
            BridgeTrackRating::Hidden => None,
            BridgeTrackRating::Stars { mine } => {
                let rate = Rc::new(move |stars, window: &mut Window, cx: &mut App| {
                    choose(TrackCommand::Rate(stars), window, cx)
                });
                Some(RateMenu { stars: mine, raters: &[], rate }.entry(strings))
            }
            BridgeTrackRating::Heart { hearted } => {
                let set_hearted = Rc::new(move |hearted, window: &mut Window, cx: &mut App| {
                    choose(TrackCommand::SetHearted(hearted), window, cx)
                });
                Some(HeartMenuItem { hearted, set_hearted }.entry(strings))
            }
        }
    }
}
