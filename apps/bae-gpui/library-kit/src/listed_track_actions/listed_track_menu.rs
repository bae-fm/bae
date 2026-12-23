//! The menu of a row in a track list other than the album page, and of the
//! playing track: the Mac's `ListedTrackMenu`.

use std::rc::Rc;

use bae_gpui_album_tracks::{
    ChooseTrackCommand, MenuTracks, TrackCommand, TrackMenu, TrackRemoval,
};
use bae_gpui_bae_kit::{BridgeListedTrack, BridgeTrackList};
use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{AnchorBounds, ContextMenu, WindowAction};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{App, FocusHandle, InteractiveElement, ParentElement, Styled};

use super::ListedTrackActions;

/// Which track's menu a row opens.
#[derive(Clone)]
pub enum ListedTrackRow {
    /// The playing track's menu, which has no Play or removal and acts on the
    /// track alone; no menu opens without a track, as when it has left the
    /// library.
    Playing(Option<BridgeListedTrack>),
    /// A row of a list the person picks several tracks in.
    Listed {
        track: BridgeListedTrack,
        list: BridgeTrackList,
        /// What the menu's Play does where the list plays from its own place;
        /// without it the track's release plays from the track.
        play: Option<WindowAction>,
        /// What takes the track out of the list, where the person can.
        removal: Option<(TrackRemoval, WindowAction)>,
    },
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave>
    ListedTrackActions<H, C, E>
{
    /// Wrap the caller's row in its track menu, which a right click and the
    /// keyboard open, with the track's Credits in a popover from the row.
    /// `focus` is the row's, which gets the keys back.
    pub fn attach_menu<V: InteractiveElement + ParentElement + Styled>(
        &self,
        view: V,
        row: ListedTrackRow,
        focus: FocusHandle,
        anchor: AnchorBounds,
    ) -> V {
        let (track, list, play, removal) = match row {
            ListedTrackRow::Playing(None) => return view,
            ListedTrackRow::Playing(Some(track)) => (track, None, None, None),
            ListedTrackRow::Listed { track, list, play, removal } => {
                (track, Some(list), play, removal)
            }
        };
        let actions = self.clone();
        let view = view.track_focus(&focus).relative().child(anchor.record());
        let stack = actions.parts.save_as.stack.clone();
        let entries = {
            let anchor = anchor.clone();
            Rc::new(move |cx: &mut App| {
                // The menu acts on the tracks picked when it opens.
                let picked = list
                    .as_ref()
                    .map(|_| actions.parts.ui.read(cx).track_targets(&track.track_id, cx))
                    .filter(|targets| targets.len() > 1);
                let tracks = match &picked {
                    Some(picked) => MenuTracks::Picked(picked.len()),
                    None => MenuTracks::One {
                        play: list.is_some(),
                        rating: actions.shown_rating(&track, cx),
                        go_to_album: true,
                        removal: removal.as_ref().map(|(removal, _)| *removal),
                    },
                };
                let choose = actions.choose(
                    track.clone(),
                    // The playing track's menu acts on a track of its release.
                    list.clone().unwrap_or(BridgeTrackList::Release),
                    picked,
                    play.clone(),
                    removal.as_ref().map(|(_, remove)| remove.clone()),
                    anchor.clone(),
                );
                let strings = actions.parts.save_as.strings.clone();
                let playlists = actions.playlist_choices(cx);
                TrackMenu { tracks, playlists: &playlists, choose }.entries(strings.read(cx))
            })
        };
        ContextMenu { stack, focus, anchor, entries }.attach(view)
    }

    /// What runs an opened menu's entry. `picked` is the several tracks picked
    /// together, none for the row's track alone.
    fn choose(
        &self,
        track: BridgeListedTrack,
        list: BridgeTrackList,
        picked: Option<Vec<String>>,
        play: Option<WindowAction>,
        remove: Option<WindowAction>,
        anchor: AnchorBounds,
    ) -> ChooseTrackCommand {
        let actions = self.clone();
        Rc::new(move |command, window, cx| {
            let id = &track.track_id;
            let tracks = || picked.clone().unwrap_or_else(|| vec![id.clone()]);
            // One track queues as a track of its release, whichever list shows it.
            let queued = || match &picked {
                Some(_) => list.clone(),
                None => BridgeTrackList::Release,
            };
            match command {
                TrackCommand::Play => match (&picked, &play) {
                    (Some(picked), _) => {
                        actions.play_picked(list.clone(), picked.clone(), window, cx)
                    }
                    (None, Some(play)) => play(window, cx),
                    (None, None) => actions.play_release(&track, window, cx),
                },
                TrackCommand::PlayNext => actions.add_next(queued(), tracks(), window, cx),
                TrackCommand::AddToQueue => actions.add_to_queue(queued(), tracks(), window, cx),
                TrackCommand::Rate(stars) => actions.rate(id, stars, window, cx),
                TrackCommand::SetHearted(hearted) => actions.set_hearted(id, hearted, window, cx),
                TrackCommand::AddToPlaylist(playlist) => {
                    actions.add_to_playlist(playlist, list.clone(), tracks(), window, cx)
                }
                TrackCommand::NewPlaylist => actions.new_playlist(list.clone(), tracks(), cx),
                TrackCommand::Credits => actions.show_credits(id.clone(), anchor.get(), window, cx),
                TrackCommand::SaveAs => actions.save_as(id.clone(), window, cx),
                TrackCommand::GoToAlbum => actions.go_to_album(&track, cx),
                // The menu offers it only with a removal.
                TrackCommand::Remove => {
                    if let Some(remove) = &remove {
                        remove(window, cx);
                    }
                }
            }
        })
    }
}
