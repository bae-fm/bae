//! A track row's menu.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, BridgeStars, BridgeTrackRating};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{App, Window};

use crate::{GpuiPlaylistsAddToPlaylist, HeartMenuItem, RateMenu, TrackPlaylistChoices};

/// Where a list's own menu line takes a track out of: a playlist the person
/// owns, or the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackRemoval {
    FromPlaylist,
    FromQueue,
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
    Credits,
    SaveAs,
    GoToAlbum,
    Remove,
}

pub type ChooseTrackCommand = Rc<dyn Fn(TrackCommand, &mut Window, &mut App)>;

/// The tracks a menu acts on.
#[derive(Clone, Copy, Debug)]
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
            GpuiPlaylistsAddToPlaylist {
                choices: self.playlists,
                add: Rc::new(move |playlist, window, cx| {
                    add(TrackCommand::AddToPlaylist(playlist.to_owned()), window, cx)
                }),
                new_playlist: Rc::new(move |window, cx| {
                    new_playlist(TrackCommand::NewPlaylist, window, cx)
                }),
            }
            .entry(strings)
        };
        match self.tracks {
            MenuTracks::Picked(count) => {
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
                if play {
                    entries.push(item(text!(strings, Localizable, "Play"), TrackCommand::Play));
                }
                entries
                    .push(item(text!(strings, Localizable, "Play next"), TrackCommand::PlayNext));
                entries.push(item(
                    text!(strings, Localizable, "Add to queue"),
                    TrackCommand::AddToQueue,
                ));
                entries.push(MenuEntry::Divider);
                entries.extend(self.rating_entry(rating, strings));
                entries.extend(playlists);
                entries.push(item(text!(strings, Localizable, "Credits"), TrackCommand::Credits));
                entries.push(item(text!(strings, Localizable, "Save as…"), TrackCommand::SaveAs));
                if go_to_album {
                    entries.push(MenuEntry::Divider);
                    let title = text!(strings, Localizable, "Go to album");
                    entries.push(item(title, TrackCommand::GoToAlbum));
                }
                if let Some(removal) = removal {
                    let title = match removal {
                        TrackRemoval::FromPlaylist => {
                            text!(strings, Localizable, "Remove from playlist")
                        }
                        TrackRemoval::FromQueue => {
                            text!(strings, Localizable, "Remove from queue")
                        }
                    };
                    entries.push(MenuEntry::Divider);
                    entries.push(item(title, TrackCommand::Remove));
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
