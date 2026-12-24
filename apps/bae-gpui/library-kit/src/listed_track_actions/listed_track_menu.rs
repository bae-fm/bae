//! The menu of a row in a track list other than the album page, and of the
//! playing track: the Mac's `ListedTrackMenu`.

use std::rc::Rc;

use bae_gpui_album_tracks::{
    ChooseTrackCommand, MenuTracks, TrackCommand, TrackMenu, TrackRemoval,
};
use bae_gpui_bae_kit::{text, BridgeListedTrack, BridgeTrackList, BridgeTrackRating};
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
    Listed { track: BridgeListedTrack, listing: TrackListing },
    /// A row of the album page, which lists its release and shows its album,
    /// so the menu has no Go to album.
    Release { release_id: String, track_id: String, rating: BridgeTrackRating },
}

/// The track a row's menu acts on.
struct MenuTrack {
    track_id: String,
    release_id: String,
    /// The rating the row's read holds.
    rating: BridgeTrackRating,
    /// The album Go to album opens; a row whose page shows its album has none.
    album_id: Option<String>,
}

impl MenuTrack {
    fn listed(track: BridgeListedTrack) -> Self {
        Self {
            track_id: track.track_id,
            release_id: track.display.release_id,
            rating: track.rating,
            album_id: Some(track.display.album_id),
        }
    }
}

/// The list a row is in, and what the list itself does with the row's track.
#[derive(Clone)]
pub struct TrackListing {
    pub list: BridgeTrackList,
    /// What the menu's Play does where the list plays from its own place;
    /// without it the track's release plays from the track.
    pub play: Option<WindowAction>,
    /// What takes the track out of the list, where the person can.
    pub removal: Option<TrackRemoval>,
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
        let (track, listing) = match row {
            ListedTrackRow::Playing(None) => return view,
            ListedTrackRow::Playing(Some(track)) => (MenuTrack::listed(track), None),
            ListedTrackRow::Listed { track, listing } => (MenuTrack::listed(track), Some(listing)),
            ListedTrackRow::Release { release_id, track_id, rating } => {
                let listing =
                    TrackListing { list: BridgeTrackList::Release, play: None, removal: None };
                (MenuTrack { track_id, release_id, rating, album_id: None }, Some(listing))
            }
        };
        let track = Rc::new(track);
        let actions = self.clone();
        let view = view.track_focus(&focus).relative().child(anchor.record());
        let stack = actions.parts.save_as.stack.clone();
        let entries = {
            let anchor = anchor.clone();
            Rc::new(move |cx: &mut App| {
                // The menu acts on the tracks picked when it opens.
                let picked = listing
                    .as_ref()
                    .map(|_| actions.parts.ui.read(cx).track_targets(&track.track_id, cx))
                    .filter(|targets| targets.len() > 1);
                let tracks = match &picked {
                    Some(picked) => MenuTracks::Picked(picked.len()),
                    None => MenuTracks::One {
                        play: listing.is_some(),
                        rating: actions.shown_rating(&track.track_id, track.rating, cx),
                        go_to_album: track.album_id.is_some(),
                        removal: listing.as_ref().and_then(|listing| listing.removal.clone()),
                    },
                };
                let choose = actions.choose(track.clone(), listing.clone(), picked, anchor.clone());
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
        track: Rc<MenuTrack>,
        listing: Option<TrackListing>,
        picked: Option<Vec<String>>,
        anchor: AnchorBounds,
    ) -> ChooseTrackCommand {
        let actions = self.clone();
        // The playing track's menu acts on a track of its release.
        let (list, play) = match listing {
            Some(listing) => (listing.list, listing.play),
            None => (BridgeTrackList::Release, None),
        };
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
                    (None, None) => {
                        let release = track.release_id.clone();
                        actions.play_release(release, id.clone(), window, cx)
                    }
                },
                TrackCommand::PlayNext => actions.add_next(queued(), tracks(), window, cx),
                TrackCommand::AddToQueue => actions.add_to_queue(queued(), tracks(), window, cx),
                TrackCommand::Rate(stars) => actions.rate(id, stars, window, cx),
                TrackCommand::SetHearted(hearted) => actions.set_hearted(id, hearted, window, cx),
                TrackCommand::AddToPlaylist(playlist) => {
                    actions.add_to_playlist(playlist, list.clone(), tracks(), window, cx)
                }
                TrackCommand::NewPlaylist => actions.new_playlist(list.clone(), tracks(), cx),
                TrackCommand::ShowReadFailure(error) => {
                    actions.show_read_failure(error, window, cx)
                }
                TrackCommand::Credits => actions.show_credits(id.clone(), anchor.get(), window, cx),
                TrackCommand::SaveAs => {
                    // The album page's rows are the ones with no album to go to.
                    let title = track.album_id.is_none().then(|| {
                        let words = actions.parts.save_as.strings.read(cx);
                        text!(words, Localizable, "Export failed").into_owned()
                    });
                    actions.save_as(id.clone(), title, window, cx)
                }
                TrackCommand::GoToAlbum => {
                    let album = track.album_id.clone().expect("only a menu of an album offers it");
                    actions.go_to_album(album, track.release_id.clone(), id.clone(), cx)
                }
            }
        })
    }
}
