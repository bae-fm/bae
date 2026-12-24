//! The side pane, with its play queue and history.

mod history_empty;
mod history_page;
mod history_row_view;
mod playback_queue;
mod progress_strip;
mod queue_card_play_button;
mod queue_card_track;
mod queue_entry_row;
mod queue_now_playing_card;
mod queue_placeholder_row;
mod queue_section;
mod queue_shifted_item;
mod queue_table;
mod queue_table_layout;
mod shuffle_button;
mod side_pane;
mod side_pane_container;
mod side_pane_header;

pub use history_empty::GpuiHistoryEmpty;
pub use history_page::GpuiHistoryPage;
pub use playback_queue::GpuiPlaybackQueue;
pub use progress_strip::GpuiProgressStrip;
pub use queue_now_playing_card::GpuiQueueNowPlayingCard;
pub use queue_placeholder_row::GpuiQueuePlaceholderRow;
pub use queue_section::{GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle};
pub use queue_table::GpuiQueueTable;
pub use queue_table_layout::{LaneItem, LaneItems, QueueDrop, QueuePayload, QueueTableLayout};
pub use shuffle_button::{GpuiShuffleButton, SetShuffle};
pub use side_pane::GpuiSidePane;
pub use side_pane_container::{GpuiSidePaneContainer, SidePaneParts};
pub use side_pane_header::{GpuiSidePaneHeader, SelectSidePaneTab};
