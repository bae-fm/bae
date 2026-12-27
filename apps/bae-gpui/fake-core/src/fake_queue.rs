use std::{
    future::Future,
    num::NonZeroU32,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    BridgeError, BridgeQueueEntry, BridgeQueueGap, BridgeTrackList, BridgeUpcomingEntry,
};
use bae_gpui_bae_kit_services::{LibraryListCount, Queue, UpcomingQueries};

use crate::{
    list_reads::{live_list_reads, Beside, Changes},
    OwedAnswers, RecordedCall,
};

/// What the upcoming list's reads answer.
#[derive(Clone)]
pub enum FakeUpcomingAnswer {
    /// The reads give these entries.
    Entries(Vec<BridgeQueueEntry>),
    /// A window reads the first `read` of `entries`, and its read of the rest
    /// fails with `error`.
    FailsAfter { entries: Vec<BridgeQueueEntry>, read: usize, error: BridgeError },
    /// The reads fail.
    Fails(BridgeError),
}

/// The entries that a test gives the upcoming list in place of the ones it
/// opened with, and the play that filled them.
#[derive(Clone, Default)]
pub struct FakeUpcoming {
    given: Arc<Mutex<Given>>,
    changes: Changes,
}

#[derive(Default)]
struct Given {
    entries: Option<Vec<BridgeQueueEntry>>,
    play: i64,
}

impl FakeUpcoming {
    /// Answer the upcoming list's reads with `entries` of the same play, the
    /// open reads now and the later ones as they open. A read that opened on a
    /// failure stays failed.
    pub fn give(&self, entries: Vec<BridgeQueueEntry>) {
        self.given.lock().unwrap().entries = Some(entries);
        self.changes.changed();
    }

    /// [`Self::give`] with `entries` of another play.
    pub fn give_another_play(&self, entries: Vec<BridgeQueueEntry>) {
        self.given.lock().unwrap().play += 1;
        self.give(entries);
    }

    /// The upcoming list's queries in each order, over `first` until a test
    /// gives entries.
    pub(super) fn reads(
        &self,
        line: &OwedAnswers,
        first: FakeUpcomingAnswer,
    ) -> Box<dyn Fn(bool) -> UpcomingQueries + Send + Sync> {
        let (first, fails_after) = match first {
            FakeUpcomingAnswer::Entries(entries) => (Ok(entries), None),
            FakeUpcomingAnswer::FailsAfter { entries, read, error } => {
                (Ok(entries), Some((read, error)))
            }
            FakeUpcomingAnswer::Fails(error) => (Err(error), None),
        };
        let (given, line) = (self.clone(), line.clone());
        Box::new(move |shuffled| {
            let (latest, first) = (given.given.clone(), first.clone());
            let rows = move || -> Result<Arc<[BridgeUpcomingEntry]>, BridgeError> {
                let latest = latest.lock().unwrap();
                let play = latest.play;
                let mut entries = latest.entries.clone().map_or_else(|| first.clone(), Ok)?;
                if shuffled {
                    entries.reverse();
                }
                Ok(entries.into_iter().map(|entry| BridgeUpcomingEntry { play, entry }).collect())
            };
            // Only a new read answers after a failure, as the person's Retry
            // makes one.
            let changes = if rows().is_ok() { given.changes.clone() } else { Changes::default() };
            let counted = rows.clone();
            live_list_reads(
                &line,
                &changes,
                "upcoming",
                format!("upcoming {shuffled}"),
                rows,
                |_, _, _: &[()]| Beside::default(),
                move || {
                    let rows = counted()?.len();
                    Ok(LibraryListCount { rows, items: rows, extra: () })
                },
                None,
                fails_after.clone(),
                Some(PartialEq::eq),
            )
        })
    }
}

#[derive(Default)]
pub struct FakeQueue {
    pub line: OwedAnswers,
    pub add: Option<Result<Option<NonZeroU32>, BridgeError>>,
    pub edit: Option<Result<(), BridgeError>>,
    pub move_entry: Option<Result<Option<u64>, BridgeError>>,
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
        gap: BridgeQueueGap,
    ) -> Result<Option<u64>, BridgeError> {
        let arguments = format!("{entry_id}, {gap:?}");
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
