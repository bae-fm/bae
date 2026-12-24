//! The side pane’s play queue and history.

mod playback_queue;
mod progress_strip;
mod queue_now_playing_card;
mod queue_placeholder_row;
mod queue_section;
mod shuffle_button;

pub use playback_queue::GpuiPlaybackQueue;
pub use progress_strip::GpuiProgressStrip;
pub use queue_now_playing_card::{GoToNowPlaying, GpuiQueueNowPlayingCard};
pub use queue_placeholder_row::GpuiQueuePlaceholderRow;
pub use queue_section::{GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle};
pub use shuffle_button::{GpuiShuffleButton, SetShuffle};
