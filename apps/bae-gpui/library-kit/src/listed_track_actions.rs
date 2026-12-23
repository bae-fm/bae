//! What a list's track menu and rows do with a track: the Mac's
//! `ListedTrackActions`.

mod listed_track_menu;
mod picks_track;

pub use listed_track_menu::{ListedTrackRow, TrackListing};
pub use picks_track::{clear_picks_while_shown, TrackDrag};

use std::rc::Rc;

use bae_gpui_album_tracks::{
    GpuiTrackCredits, OpenLink, OpenWork, SaveFailure, TrackCreditsParts, TrackPlaylistChoices,
    TrackSaveAs,
};
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeListedTrack, BridgeRatingTarget,
    BridgeStars, BridgeTrackList, BridgeTrackRating,
};
use bae_gpui_bae_kit_services::{
    AlbumWrites, Library, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle, PendingHeart,
    Playback, PlaybackStore, PlaylistWrites, Queue,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::{
    drag_payload::DragSession,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{SheetRequest, UiStore},
};
use gpui::{App, AppContext, Bounds, Entity, Pixels, Window};

use crate::commands::Commands;

/// The actions every list of the window shares.
pub struct ListedTrackActions<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> {
    parts: Rc<Parts<H, C, E>>,
    /// The heart chosen on a track, which its rows show until the write
    /// returns, wherever the row is drawn.
    pending_heart: Entity<PendingHeart>,
}

/// What the actions run over.
struct Parts<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> {
    library: Rc<Library<H>>,
    ui: Entity<UiStore>,
    projections: Entity<LibraryProjectionStore>,
    /// Runs the calls and shows their failures.
    commands: Commands,
    /// The window's Save as, whose stack, theme and strings the menus and
    /// Credits also use.
    save_as: TrackSaveAs<C, E>,
    /// The drags of the open library, which a drag of rows starts.
    drag: Rc<DragSession>,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> Clone for ListedTrackActions<H, C, E> {
    fn clone(&self) -> Self {
        Self { parts: self.parts.clone(), pending_heart: self.pending_heart.clone() }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave>
    ListedTrackActions<H, C, E>
{
    pub fn new(
        library: Rc<Library<H>>,
        ui: Entity<UiStore>,
        projections: Entity<LibraryProjectionStore>,
        playback_store: Entity<PlaybackStore>,
        save_as: TrackSaveAs<C, E>,
        drag: Rc<DragSession>,
        unanswered: UnansweredCount,
        on_cancel_error: Rc<dyn Fn(BridgeError)>,
        cx: &mut App,
    ) -> Self {
        let reads = library.playlist_reads();
        projections.update(cx, |store, cx| store.activate_playlists(&*reads, cx));
        let pending_heart = cx.new(|_| PendingHeart::default());
        let commands =
            Commands::new(ui.clone(), save_as.strings.clone(), playback_store, unanswered.clone());
        let parts = Parts {
            library,
            ui,
            projections,
            commands,
            save_as,
            drag,
            unanswered,
            on_cancel_error,
        };
        Self { parts: Rc::new(parts), pending_heart }
    }

    /// The rating the row of `track` shows: a heart the person just chose in
    /// place of the one the row's read holds, until the write returns.
    pub fn shown_rating(&self, track: &BridgeListedTrack, cx: &App) -> BridgeTrackRating {
        let target = BridgeRatingTarget::Track { id: track.track_id.clone() };
        match (&track.rating, self.pending_heart.read(cx).choice(&target)) {
            (BridgeTrackRating::Heart { .. }, Some(hearted)) => {
                BridgeTrackRating::Heart { hearted }
            }
            _ => track.rating,
        }
    }

    /// The playlists a track's menu can add to, as the library last answered.
    pub fn playlist_choices(&self, cx: &App) -> TrackPlaylistChoices {
        let projections = self.parts.projections.read(cx);
        TrackPlaylistChoices {
            targets: projections.playlist_add_targets().answer().flatten().cloned(),
            can_create: projections
                .can_create_playlist()
                .answer()
                .flatten()
                .is_some_and(|permission| permission.can_create),
        }
    }

    /// Play the track's release from the track.
    pub fn play_release(&self, track: &BridgeListedTrack, window: &mut Window, cx: &mut App) {
        let play = self.parts.library.playback().play_release(
            track.display.release_id.clone(),
            Some(track.track_id.clone()),
            false,
        );
        self.parts.commands.play(play, window, cx);
    }

    /// Play the tracks picked together in `list`, in the list's order.
    pub fn play_picked(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let play = self.parts.library.playback().play_picked_tracks(list, tracks);
        self.parts.commands.play(play, window, cx);
    }

    /// Put the tracks picked together in `list` after the playing track, in the
    /// list's order.
    pub fn add_next(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let add = self.parts.library.queue().add_picked_next(list, tracks);
        self.parts.commands.add(add, window, cx);
    }

    /// Put the tracks picked together in `list` at the end of the queue, in the
    /// list's order.
    pub fn add_to_queue(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let add = self.parts.library.queue().add_picked_to_queue(list, tracks);
        self.parts.commands.add(add, window, cx);
    }

    /// Rate the track with these stars, or clear its rating with none.
    pub fn rate(&self, track: &str, stars: Option<BridgeStars>, window: &mut Window, cx: &mut App) {
        let target = BridgeRatingTarget::Track { id: track.to_owned() };
        let write = self.parts.library.album_writes().set_rating(target, stars);
        self.parts.commands.run(write, window, cx, |(), _| {});
    }

    /// Turn the person's heart on the track on or off.
    pub fn set_hearted(&self, track: &str, hearted: bool, window: &mut Window, cx: &mut App) {
        let target = BridgeRatingTarget::Track { id: track.to_owned() };
        let writes = self.parts.library.album_writes();
        let report = self.parts.commands.report(window);
        self.pending_heart.update(cx, |pending, cx| {
            pending.choose(
                target,
                hearted,
                &*writes,
                &self.parts.unanswered,
                move |error, cx| report(&error, cx),
                cx,
            );
        });
    }

    /// Add the tracks picked in `list` to the end of the playlist, in the order
    /// the list shows them.
    pub fn add_to_playlist(
        &self,
        playlist: String,
        list: BridgeTrackList,
        tracks: Vec<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let write = self.parts.library.playlist_writes().append_picked(playlist, list, tracks);
        self.parts.commands.run(write, window, cx, |(), _| {});
    }

    /// Ask for the name of a new playlist of the tracks picked in `list`.
    pub fn new_playlist(&self, list: BridgeTrackList, tracks: Vec<String>, cx: &mut App) {
        let request = SheetRequest::NewPlaylist { source: Some(list), tracks };
        self.parts.ui.update(cx, |ui, cx| ui.present_sheet(request, cx));
    }

    /// Ask for the format and the place, and save the track.
    pub fn save_as(&self, track: String, window: &mut Window, cx: &mut App) {
        let strings = self.parts.save_as.strings.clone();
        let ui = self.parts.ui.clone();
        let window_id = window.window_handle().window_id();
        let failed = Rc::new(move |failure: SaveFailure, cx: &mut App| {
            if let Some(error) = failure.display_error(strings.read(cx)) {
                ui.update(cx, |ui, cx| ui.show_error(window_id, error, None, cx));
            }
        });
        self.parts.save_as.start(track, self.parts.unanswered.clone(), failed, window, cx);
    }

    /// Open the track's album at the track.
    pub fn go_to_album(&self, track: &BridgeListedTrack, cx: &mut App) {
        let display = &track.display;
        let (album, release) = (display.album_id.clone(), display.release_id.clone());
        let track = track.track_id.clone();
        self.parts.ui.update(cx, |ui, cx| {
            ui.navigate_to_album(album, Some(track), Some(release), cx);
        });
    }

    /// Show the track's Credits in a popover under the control at `anchor`.
    pub fn show_credits(
        &self,
        track: String,
        anchor: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let ui = self.parts.ui.clone();
        let open_link: OpenLink = Rc::new(move |link, _, cx| {
            ui.update(cx, |ui, cx| ui.open_link(link, cx));
        });
        let ui = self.parts.ui.clone();
        let open_work: OpenWork = Rc::new(move |work, _, cx| {
            ui.update(cx, |ui, cx| ui.open_work(work, cx));
        });
        let parts = TrackCreditsParts {
            stack: self.parts.save_as.stack.clone(),
            theme: self.parts.save_as.theme.clone(),
            strings: self.parts.save_as.strings.clone(),
            open_link,
            open_work,
            on_cancel_error: self.parts.on_cancel_error.clone(),
        };
        let reads = self.parts.library.album_page_reads();
        let unanswered = &self.parts.unanswered;
        GpuiTrackCredits::open(&*reads, track, anchor, parts, unanswered, window, cx);
    }
}
