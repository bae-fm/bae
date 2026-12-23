use std::{future::Future, num::NonZeroU32, sync::Arc};

use bae_bridge_playback::{BridgePlayback, BridgeQueueLane};
use bae_bridge_shared::BridgeTrackList;
use bae_gpui_bae_kit::BridgeError;

use crate::{BridgeListQueries, UpcomingQueries};

/// The queue's writes, and the reads of the context's upcoming tracks. Reorder, remove and skip
/// target one row by its entry id.
pub trait Queue: Send + Sync + 'static {
    /// An add or an insert answers how many tracks it put in, `None` when it put in none.
    fn add_to_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static;
    fn add_next(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static;
    /// Add the tracks a person picked in `list`, `track_ids` in no order, to the end of Up Next:
    /// core puts them in the order the list shows them.
    fn add_picked_to_queue(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static;
    /// Add the tracks a person picked in `list`, `track_ids` in no order, to the front of Up
    /// Next, in the order the list shows them.
    fn add_picked_next(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static;
    fn insert_in_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
        index: u32,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static;
    /// Remove the row `entry_id`. A row the queue no longer holds is already gone, and this
    /// answers as if it had removed it.
    fn remove_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Empty the manual lane, leaving the context lane playing.
    fn clear_up_next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Drop the context lane. The playing track keeps playing.
    fn clear_playing_from(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Move `entry_id` to `position` among the rows `lane` shows, or to the lane's end when
    /// `position` is past the last row. Answers `false` when the entry is no longer in `lane`
    /// and core moved nothing.
    fn reorder_entry(
        self: Arc<Self>,
        entry_id: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> impl Future<Output = Result<bool, BridgeError>> + Send + 'static;
    /// Skip to the row `entry_id`. A row the queue no longer holds is not skipped to, and this
    /// answers as if it had been.
    fn skip_to_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Flip the playing context between sequential and shuffled order.
    fn set_shuffle(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// The live queries of the context's upcoming tracks, in the lane's own order, or shuffled
    /// when `shuffled` is true.
    fn upcoming_queries(self: Arc<Self>, shuffled: bool) -> UpcomingQueries;
}

impl Queue for BridgePlayback {
    async fn add_to_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        BridgePlayback::add_to_queue(self, track_ids).await.map(NonZeroU32::new)
    }

    async fn add_next(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        BridgePlayback::add_next(self, track_ids).await.map(NonZeroU32::new)
    }

    async fn add_picked_to_queue(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        BridgePlayback::add_picked_to_queue(self, list, track_ids).await.map(NonZeroU32::new)
    }

    async fn add_picked_next(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        BridgePlayback::add_picked_next(self, list, track_ids).await.map(NonZeroU32::new)
    }

    async fn insert_in_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
        index: u32,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        BridgePlayback::insert_in_queue(self, track_ids, index).await.map(NonZeroU32::new)
    }

    fn remove_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::remove_entry(self, entry_id)
    }

    fn clear_up_next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::clear_up_next(self)
    }

    fn clear_playing_from(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::clear_playing_from(self)
    }

    fn reorder_entry(
        self: Arc<Self>,
        entry_id: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> impl Future<Output = Result<bool, BridgeError>> + Send + 'static {
        BridgePlayback::reorder_entry(self, entry_id, lane, position)
    }

    fn skip_to_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::skip_to_entry(self, entry_id)
    }

    fn set_shuffle(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        BridgePlayback::set_shuffle(self, on)
    }

    fn upcoming_queries(self: Arc<Self>, shuffled: bool) -> UpcomingQueries {
        BridgeListQueries::upcoming(self, shuffled)
    }
}
