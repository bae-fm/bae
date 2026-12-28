//! What a list's track menu and rows do with a track: the Mac's
//! `ListedTrackActions`.

mod drag_copy;
mod drawn_track;
mod listed_track_menu;
mod picks_track;
mod playlist_drags;

pub use drag_copy::TrackRowDragCopy;
pub use drawn_track::DrawnTrack;
pub use listed_track_menu::{ListedTrackRow, TrackListing};
pub use picks_track::{clear_picks_while_shown, TrackDrag};

use std::rc::Rc;

use bae_gpui_album_tracks::{
    CreditsParts, GpuiTrackCredits, OpenLink, OpenWork, SaveFailure, TrackPlaylistChoices,
    TrackSaveAs, TrackSaves,
};
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::GpuiWindowTheme,
    BridgeAlbumRating, BridgeError, BridgeRatingTarget, BridgeStars, BridgeTrackList,
    BridgeTrackRating,
};
use bae_gpui_bae_kit_services::{
    AlbumWrites, Library, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle, PendingHeart,
    Playback, PlaybackStore, PlaylistWrites, Queue,
};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::{
    drag_payload::DragSession,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{SheetRequest, UiStore},
};
use gpui::{App, AppContext, Bounds, Context, Entity, Pixels, Subscription, Window};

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
    /// The share each running save of one track has written, which the rows follow.
    track_saves: LatestStream<f64>,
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
        track_saves: LatestStream<f64>,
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
            track_saves,
            drag,
            unanswered,
            on_cancel_error,
        };
        Self { parts: Rc::new(parts), pending_heart }
    }

    /// The window's parts that a popover or a sheet of names and works opens with: a name
    /// or a work opens its page.
    pub fn credits_parts(&self) -> CreditsParts {
        let ui = self.parts.ui.clone();
        let open_link: OpenLink = Rc::new(move |link, _, cx| {
            ui.update(cx, |ui, cx| ui.open_link(link, cx));
        });
        let ui = self.parts.ui.clone();
        let open_work: OpenWork = Rc::new(move |work, _, cx| {
            ui.update(cx, |ui, cx| ui.open_work_page(work, cx));
        });
        CreditsParts {
            stack: self.parts.save_as.stack.clone(),
            theme: self.parts.save_as.theme.clone(),
            strings: self.parts.save_as.strings.clone(),
            open_link,
            open_work,
            on_cancel_error: self.parts.on_cancel_error.clone(),
        }
    }

    /// The running saves of single tracks, which the rows follow.
    pub fn track_saves(&self) -> TrackSaves {
        TrackSaves {
            shares: self.parts.track_saves.clone(),
            theme: self.parts.save_as.theme.clone(),
        }
    }

    /// The window's navigation, picks and errors.
    pub fn ui(&self) -> &Entity<UiStore> {
        &self.parts.ui
    }

    /// The window's theme, which the rows and their menus draw in.
    pub fn theme(&self) -> &Entity<GpuiWindowTheme> {
        &self.parts.save_as.theme
    }

    /// The window's stack, which menus, popovers and alerts open in.
    pub fn stack(&self) -> &Entity<Presentations> {
        &self.parts.save_as.stack
    }

    /// The window's strings.
    pub fn strings(&self) -> &Entity<Strings> {
        &self.parts.save_as.strings
    }

    /// The rating the row of `track` shows, whose read holds `rating`: a heart
    /// the person just chose in place of that one, until the write returns.
    pub fn shown_rating(
        &self,
        track: &str,
        rating: BridgeTrackRating,
        cx: &App,
    ) -> BridgeTrackRating {
        let target = BridgeRatingTarget::Track { id: track.to_owned() };
        match (rating, self.pending_heart.read(cx).choice(&target)) {
            (BridgeTrackRating::Heart { .. }, Some(hearted)) => {
                BridgeTrackRating::Heart { hearted }
            }
            _ => rating,
        }
    }

    /// The rating the page of `album` shows, whose read holds `rating`: a heart
    /// the person just chose in place of that one, until the write returns.
    pub fn shown_album_rating(
        &self,
        album: &str,
        rating: &BridgeAlbumRating,
        cx: &App,
    ) -> BridgeAlbumRating {
        let target = BridgeRatingTarget::Album { id: album.to_owned() };
        match (rating, self.pending_heart.read(cx).choice(&target)) {
            (BridgeAlbumRating::Heart { hearters, .. }, Some(hearted)) => {
                BridgeAlbumRating::Heart { hearted, hearters: hearters.clone() }
            }
            _ => rating.clone(),
        }
    }

    /// Call `changed` as a heart is chosen or its write returns, which changes
    /// what [`Self::shown_rating`] says.
    pub fn observe_hearts<T: 'static>(
        &self,
        cx: &mut Context<T>,
        mut changed: impl FnMut(&mut T, &mut Context<T>) + 'static,
    ) -> Subscription {
        cx.observe(&self.pending_heart, move |view, _, cx| changed(view, cx))
    }

    /// The playlists a track's menu can add to, as the library last answered.
    pub fn playlist_choices(&self, cx: &App) -> TrackPlaylistChoices {
        let projections = self.parts.projections.read(cx);
        TrackPlaylistChoices::read(
            projections.playlist_add_targets(),
            projections.playlist_add_targets_empty(),
            projections.can_create_playlist(),
        )
    }

    /// Show in the window's alert why the library could not be read.
    pub fn show_read_failure(&self, error: DisplayError, window: &Window, cx: &mut App) {
        let words = self.parts.save_as.strings.read(cx);
        let title = text!(words, Localizable, "Could not read your library").into_owned();
        let window_id = window.window_handle().window_id();
        self.parts.ui.update(cx, |ui, cx| ui.show_error(window_id, error, Some(title), cx));
    }

    /// Play the release from the track.
    pub fn play_release(&self, release: String, track: String, window: &mut Window, cx: &mut App) {
        let play = self.parts.library.playback().play_release(release, Some(track), false);
        self.parts.commands.play(play, window, cx);
    }

    /// Pause the playing track.
    pub fn pause(&self) {
        self.parts.library.playback().pause();
    }

    /// Resume the paused track.
    pub fn resume(&self) {
        self.parts.library.playback().resume();
    }

    /// Report a bug that a list of tracks found, and show the person that
    /// something went wrong.
    pub fn show_bug(
        &self,
        operation: &'static str,
        bug: impl Into<AppBug>,
        window: &Window,
        cx: &mut App,
    ) {
        let bug = bug.into();
        let error = BridgeError::internal(&bug);
        self.parts.library.reporter().report(operation, bug);
        self.parts.commands.report(window)(&error, cx);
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
        self.choose_heart(BridgeRatingTarget::Track { id: track.to_owned() }, hearted, window, cx);
    }

    /// Turn the person's heart on the album on or off.
    pub fn set_album_hearted(&self, album: &str, hearted: bool, window: &mut Window, cx: &mut App) {
        self.choose_heart(BridgeRatingTarget::Album { id: album.to_owned() }, hearted, window, cx);
    }

    fn choose_heart(
        &self,
        target: BridgeRatingTarget,
        hearted: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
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
        let request = SheetRequest::NewPlaylist { list, tracks };
        self.parts.ui.update(cx, |ui, cx| ui.present_sheet(request, cx));
    }

    /// Ask for the format and the place, and save the track. The alert of a save that fails
    /// has `failure_title`, for a row of a page that doesn't show what failed.
    pub fn save_as(
        &self,
        track: String,
        failure_title: Option<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let strings = self.parts.save_as.strings.clone();
        let ui = self.parts.ui.clone();
        let window_id = window.window_handle().window_id();
        let failed = Rc::new(move |failure: SaveFailure, cx: &mut App| {
            if let Some(error) = failure.display_error(strings.read(cx)) {
                let title = failure_title.clone();
                ui.update(cx, |ui, cx| ui.show_error(window_id, error, title, cx));
            }
        });
        self.parts.save_as.start(track, self.parts.unanswered.clone(), failed, window, cx);
    }

    /// Open the album at the track of its release.
    pub fn go_to_album(&self, album: String, release: String, track: String, cx: &mut App) {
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
        let parts = self.credits_parts();
        let reads = self.parts.library.album_page_reads();
        let unanswered = &self.parts.unanswered;
        GpuiTrackCredits::open(&*reads, track, anchor, parts, unanswered, window, cx);
    }
}
