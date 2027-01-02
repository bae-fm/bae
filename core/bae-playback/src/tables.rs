//! Playback's own tables in the library's store: the queue's lanes and its
//! row, the device-local rows of where to resume and of the volume and mute,
//! and the host rows the screens read what playback is doing from,
//! `playback_now`, `playback_failure` and `playback_timeline`, with the reads
//! that show a queued or playing track.
//! [`PlaybackQueueTables`], [`PlaybackNowRow`] and [`PlaybackTimelineRow`] are
//! what the playback service writes them through, and the functions here read
//! them for everything else.

pub mod failure;
pub mod level;
pub mod now;
mod preview_target;
mod queue;
mod queue_fill;
mod queue_order;
pub mod queue_reads;
mod queue_steps;
pub mod queue_upcoming;
pub mod resume;
pub mod timeline;
mod track_display;

pub use failure::dismiss_playback_failure;
#[cfg(any(test, feature = "test-utils"))]
pub use level::{fail_level_writes_for_test, lose_playback_level_for_test};
pub use level::{playback_level, PlaybackLevel};
#[cfg(any(test, feature = "test-utils"))]
pub use now::now_playing;
#[cfg(any(test, feature = "test-utils"))]
pub use now::subscribe_now_playing;
pub use now::PlaybackNowRow;
pub use preview_target::read_preview_target;
#[cfg(any(test, feature = "test-utils"))]
pub use queue::fail_queue_writes_for_test;
#[cfg(any(test, feature = "test-utils"))]
pub use queue::fill_context_lane_on;
#[cfg(feature = "test-utils")]
pub use queue::measurement::library_play;
#[cfg(any(test, feature = "test-utils"))]
pub use queue::{lose_queue_row_for_test, lose_up_next_for_test};
pub use queue::{settle_playback_queue, ManualPlace, PlaybackQueueTables};
pub use queue_fill::{ContextFill, ContextFilled, LeftOut, ReleaseStart, TracksStart};
#[cfg(any(test, feature = "test-utils"))]
pub use queue_reads::queue_value;
#[cfg(any(test, feature = "test-utils"))]
pub use queue_reads::subscribe_queue_status;
#[cfg(any(test, feature = "test-utils"))]
pub use queue_upcoming::queue_upcoming;
#[cfg(any(test, feature = "test-utils"))]
pub use resume::plant_unreadable_resume_row_for_test;
#[cfg(any(test, feature = "test-utils"))]
pub use resume::{load_playback_state, subscribe_playback_state};
pub use resume::{playback_start, PlaybackResumeRow, PlaybackStart};
pub use timeline::PlaybackTimelineRow;
pub(crate) use track_display::subscribe_playback_track_infos;
pub use track_display::track_display;
#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;

use bae_store::query::to_i64;
use bae_store::*;
use bae_store::{ReadContext, WriteContext};

/// The key of each of playback's one-row host tables.
const SINGLETON: rusqlite::types::Value = rusqlite::types::Value::Integer(1);

/// `value`, a duration, sample or count, as a host table takes it for its
/// `column`: the integer, or null when there is none.
fn integer_or_null(value: Option<u64>, column: &str) -> Result<rusqlite::types::Value, DbError> {
    Ok(value.map(|value| to_i64(value, column)).transpose()?.into())
}
