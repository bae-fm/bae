//! The context lane's entries after the playing track.

#[cfg(any(test, feature = "test-utils"))]
use crate::{QueueEntry, QueueEntryId};
#[cfg(any(test, feature = "test-utils"))]
use bae_store::{statement_rows, DbError, Store};

// The context lane's rows after its playing one in its own order: those
// placed past that order's cursor. When no track is playing, the cursor is
// NULL and the fragment gives no rows.
coven::fragment!(
    UpcomingOrdered complete { entry: i64, track_id: String, place: i64 },
    r#"
    SELECT lane.entry, lane.track_id, lane.ordered AS place
    FROM playback_context AS lane
    WHERE lane.ordered > (SELECT queue.ordered_cursor FROM playback_queue AS queue)
"#
);

// The context lane's rows after its playing one in the shuffled order: those
// placed past that order's cursor. When no track is playing, the cursor is
// NULL and the fragment gives no rows.
coven::fragment!(
    UpcomingShuffled complete { entry: i64, track_id: String, place: i64 },
    r#"
    SELECT lane.entry, lane.track_id, lane.shuffled AS place
    FROM playback_context AS lane
    WHERE lane.shuffled > (SELECT queue.shuffled_cursor FROM playback_queue AS queue)
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    UpcomingEntriesOrdered,
    r#"
    SELECT lane.entry, lane.track_id
    FROM @crate::tables::queue_upcoming::UpcomingOrdered AS lane
    ORDER BY lane.place
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    UpcomingEntriesShuffled,
    r#"
    SELECT lane.entry, lane.track_id
    FROM @crate::tables::queue_upcoming::UpcomingShuffled AS lane
    ORDER BY lane.place
"#
);

/// The context lane's entries after the playing track, in playback order.
#[cfg(any(test, feature = "test-utils"))]
pub async fn queue_upcoming(store: &Store) -> Result<Vec<QueueEntry>, DbError> {
    store
        .read(|sql| {
            let shuffled = super::queue_reads::queue_status_on(&sql)?.shuffled;
            macro_rules! entries {
                ($statement:expr) => {
                    statement_rows(&sql, &$statement)?
                        .into_iter()
                        .map(|row| QueueEntry {
                            id: QueueEntryId::Context(row.entry),
                            track_id: row.track_id,
                        })
                        .collect()
                };
            }
            Ok(if shuffled {
                entries!(UpcomingEntriesShuffledParams {})
            } else {
                entries!(UpcomingEntriesOrderedParams {})
            })
        })
        .await
}
