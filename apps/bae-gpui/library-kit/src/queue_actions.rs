//! Reads the tracks a choice of albums or tracks names and plays or queues them,
//! and shows the failures: the Mac's `QueueActions`.

use std::{cell::Cell, future::Future, num::NonZeroU32, pin::Pin, rc::Rc};

use bae_gpui_album_grid::{AlbumDrag, AlbumTargets};
use bae_gpui_bae_kit::{
    strings::Strings, BridgeError, BridgeQueueEntry, BridgeQueueLane, BridgeTrackChoice,
};
use bae_gpui_bae_kit_services::{
    Library, LibraryCalls, LibrarySessionHandle, Playback, PlaybackStore, Queue,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::{
    drag_payload::{DragSession, QueueEntryDragPayload},
    ui_store::UiStore,
};
use gpui::{App, Entity, Window};

use crate::{commands::Commands, TrackDrag};

/// What a drop on the queue carries.
pub enum Dropped {
    Albums(AlbumDrag),
    Tracks(TrackDrag),
}

/// The queue's writes and drops and the album grid's commands.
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

    /// Open the context's upcoming tracks in `store`, in the lane's current
    /// order.
    pub fn show_upcoming(&self, store: &Entity<PlaybackStore>, cx: &mut App) {
        let queue = self.library.queue();
        store.update(cx, |store, cx| store.show_upcoming(queue, cx));
    }

    /// Open the context's upcoming tracks again after a failure.
    pub fn retry_upcoming(&self, store: &Entity<PlaybackStore>, cx: &mut App) {
        let queue = self.library.queue();
        store.update(cx, |store, cx| store.retry_upcoming(queue, cx));
    }

    /// Play the queue's entry `entry_id`.
    pub fn skip_to(&self, entry_id: String, window: &Window, cx: &mut App) {
        self.commands.run(self.library.queue().skip_to_entry(entry_id), window, cx, |(), _| {});
    }

    /// Take the entry `entry_id` out of the queue.
    pub fn remove_entry(
        &self,
        entry_id: String,
        window: &Window,
        cx: &mut App,
        returned: impl FnOnce(&mut App) + 'static,
    ) {
        self.commands.write(self.library.queue().remove_entry(entry_id), window, cx, returned);
    }

    /// Move the entry `entry_id` to `position` among `lane`'s entries.
    pub fn reorder_entry(
        &self,
        entry_id: String,
        lane: BridgeQueueLane,
        position: u64,
        window: &Window,
        cx: &mut App,
        returned: impl FnOnce(&mut App) + 'static,
    ) {
        let reorder = self.library.queue().reorder_entry(entry_id, lane, position);
        self.commands.write(reorder, window, cx, returned);
    }

    /// Empty `lane`.
    pub fn clear(&self, lane: BridgeQueueLane, window: &Window, cx: &mut App) {
        let queue = self.library.queue();
        match lane {
            BridgeQueueLane::Manual => {
                self.commands.run(queue.clear_up_next(), window, cx, |(), _| {});
            }
            BridgeQueueLane::Context => {
                self.commands.run(queue.clear_playing_from(), window, cx, |(), _| {});
            }
        }
    }

    /// Put the context in shuffled order, or back in its own.
    pub fn set_shuffle(&self, on: bool, window: &Window, cx: &mut App) {
        self.commands.run(self.library.queue().set_shuffle(on), window, cx, |(), _| {});
    }

    /// The drag of a queue entry of the open library.
    pub fn entry_drag(
        &self,
        lane: BridgeQueueLane,
        entry: BridgeQueueEntry,
        from: Rc<Cell<usize>>,
    ) -> QueueEntryDragPayload {
        QueueEntryDragPayload::new(&self.drag, lane, entry, from)
    }

    /// Whether `drag` began in the open library.
    pub fn takes(&self, drag: &QueueEntryDragPayload) -> bool {
        drag.began_in(&self.drag)
    }

    /// Insert `track_ids` at `index` among the queue's added tracks.
    pub fn insert_tracks(&self, track_ids: Vec<String>, index: u32, window: &Window, cx: &mut App) {
        self.commands.add(self.library.queue().insert_in_queue(track_ids, index), window, cx);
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
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, BridgeError>>>> {
        match dropped {
            Dropped::Albums(drag) => Box::pin(drag.resolve(&self.drag, &self.library)),
            Dropped::Tracks(drag) => Box::pin(drag.resolve(&self.drag, &self.library)),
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
