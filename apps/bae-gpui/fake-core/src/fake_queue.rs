use std::{future::Future, num::NonZeroU32, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeQueueLane, BridgeTrackList};
use bae_gpui_bae_kit_services::{Queue, UpcomingQueries};

use crate::{OwedAnswers, RecordedCall};

#[derive(Default)]
pub struct FakeQueue {
    pub line: OwedAnswers,
    pub add: Option<Result<Option<NonZeroU32>, BridgeError>>,
    pub edit: Option<Result<(), BridgeError>>,
    pub move_entry: Option<Result<bool, BridgeError>>,
    /// The upcoming list's queries in each order.
    pub upcoming: Option<Box<dyn Fn(bool) -> UpcomingQueries + Send + Sync>>,
}

impl FakeQueue {
    async fn add(
        self: Arc<Self>,
        name: &'static str,
        arguments: String,
    ) -> Result<Option<NonZeroU32>, BridgeError> {
        self.line.write_answer(name, &arguments, &self.add).await
    }

    async fn edit(
        self: Arc<Self>,
        name: &'static str,
        arguments: String,
    ) -> Result<(), BridgeError> {
        self.line.write_answer(name, &arguments, &self.edit).await
    }
}

impl Queue for FakeQueue {
    fn add_to_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static {
        self.add("add_to_queue", format!("{track_ids:?}"))
    }

    fn add_next(
        self: Arc<Self>,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static {
        self.add("add_next", format!("{track_ids:?}"))
    }

    fn add_picked_to_queue(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static {
        self.add("add_picked_to_queue", format!("{list:?}, {track_ids:?}"))
    }

    fn add_picked_next(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static {
        self.add("add_picked_next", format!("{list:?}, {track_ids:?}"))
    }

    fn insert_in_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
        index: u32,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + Send + 'static {
        self.add("insert_in_queue", format!("{track_ids:?}, {index}"))
    }

    fn remove_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit("remove_entry", entry_id)
    }

    fn clear_up_next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit("clear_up_next", String::new())
    }

    fn clear_playing_from(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit("clear_playing_from", String::new())
    }

    async fn reorder_entry(
        self: Arc<Self>,
        entry_id: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> Result<bool, BridgeError> {
        let arguments = format!("{entry_id}, {lane:?}, {position}");
        self.line.write_answer("reorder_entry", &arguments, &self.move_entry).await
    }

    fn skip_to_entry(
        self: Arc<Self>,
        entry_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit("skip_to_entry", entry_id)
    }

    fn set_shuffle(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.edit("set_shuffle", on.to_string())
    }

    /// Without [`Self::upcoming`], opening the upcoming list fails the test.
    fn upcoming_queries(self: Arc<Self>, shuffled: bool) -> UpcomingQueries {
        let arguments = shuffled.to_string();
        let Some(upcoming) = &self.upcoming else {
            self.line.unexpected(RecordedCall::new("upcoming_queries", &arguments))
        };
        self.line.record_infallible_with("upcoming_queries", &arguments);
        upcoming(shuffled)
    }
}
