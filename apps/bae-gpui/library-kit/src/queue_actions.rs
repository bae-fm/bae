//! Reads the tracks a choice of albums or tracks names and plays or queues them,
//! and shows the failures: the Mac's `QueueActions`.

use std::{future::Future, num::NonZeroU32, rc::Rc};

use bae_gpui_album_grid::{AlbumDrag, AlbumTargets};
use bae_gpui_bae_kit::{strings::Strings, BridgeError, BridgeTrackChoice};
use bae_gpui_bae_kit_services::{
    Library, LibraryCalls, LibrarySessionHandle, Playback, PlaybackStore, Queue,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::{drag_payload::DragSession, ui_store::UiStore};
use gpui::{App, Entity, Window};

use crate::{commands::Commands, TrackDrag};

/// What a drop on the queue carries.
pub enum Dropped {
    Albums(AlbumDrag),
    Tracks(TrackDrag),
}

/// The queue drops and the album grid's commands.
pub struct QueueActions<H: LibrarySessionHandle> {
    library: Rc<Library<H>>,
    /// The drags of the open library, which a drop's tracks are read from.
    drag: Rc<DragSession>,
    /// Runs the calls and shows their failures.
    commands: Commands,
}

impl<H: LibrarySessionHandle + LibraryCalls> QueueActions<H> {
    pub fn new(
        library: Rc<Library<H>>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        playback_store: Entity<PlaybackStore>,
        drag: Rc<DragSession>,
        unanswered: UnansweredCount,
    ) -> Self {
        let commands = Commands::new(ui, strings, playback_store, unanswered);
        Self { library, drag, commands }
    }

    /// Play the primary releases of the grid's albums, in the grid's order.
    pub fn play_albums(&self, albums: AlbumTargets, window: &Window, cx: &mut App) {
        let AlbumTargets { album_ids, order } = albums;
        let releases =
            self.library.release_ids_in_browse_order(order.sort, order.grouping, album_ids);
        let playback = self.library.playback();
        let play = async move { playback.play_releases(releases.await?).await };
        self.commands.play(play, window, cx);
    }

    /// Append the grid's albums to the end of the queue, in the grid's order.
    pub fn add_albums_to_queue(&self, albums: AlbumTargets, window: &Window, cx: &mut App) {
        let queue = self.library.queue();
        self.apply(self.album_tracks(albums), |tracks| queue.add_to_queue(tracks), window, cx);
    }

    /// Insert the grid's albums at the front of the queue, in the grid's order.
    pub fn add_albums_next(&self, albums: AlbumTargets, window: &Window, cx: &mut App) {
        let queue = self.library.queue();
        self.apply(self.album_tracks(albums), |tracks| queue.add_next(tracks), window, cx);
    }

    /// Insert what was dropped at `index` among the queue's added tracks.
    pub fn insert_dropped(&self, dropped: &Dropped, index: u32, window: &Window, cx: &mut App) {
        let queue = self.library.queue();
        let insert = move |tracks| queue.insert_in_queue(tracks, index);
        self.apply(self.dropped_tracks(dropped), insert, window, cx);
    }

    /// Append what was dropped to the end of the queue.
    pub fn add_dropped(&self, dropped: &Dropped, window: &Window, cx: &mut App) {
        let queue = self.library.queue();
        self.apply(self.dropped_tracks(dropped), |tracks| queue.add_to_queue(tracks), window, cx);
    }

    fn album_tracks(
        &self,
        albums: AlbumTargets,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let AlbumTargets { album_ids, order } = albums;
        self.library.track_ids_of_choices(
            vec![BridgeTrackChoice::Albums { album_ids }],
            order.sort,
            order.grouping.by_artist,
        )
    }

    /// The tracks a drop names; a drag from a closed library names none.
    fn dropped_tracks(
        &self,
        dropped: &Dropped,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let (albums, tracks) = match dropped {
            Dropped::Albums(drag) => (Some(drag.resolve(&self.drag, &self.library)), None),
            Dropped::Tracks(drag) => (None, Some(drag.resolve(&self.drag, &self.library))),
        };
        async move {
            match (albums, tracks) {
                (Some(read), _) => read.await,
                (None, Some(read)) => read.await,
                (None, None) => unreachable!("a drop carries albums or tracks"),
            }
        }
    }

    /// Read the tracks, then queue them with `add`.
    fn apply<A>(
        &self,
        read: impl Future<Output = Result<Vec<String>, BridgeError>> + 'static,
        add: impl FnOnce(Vec<String>) -> A + 'static,
        window: &Window,
        cx: &mut App,
    ) where
        A: Future<Output = Result<Option<NonZeroU32>, BridgeError>> + 'static,
    {
        self.commands.add(async move { add(read.await?).await }, window, cx);
    }
}
