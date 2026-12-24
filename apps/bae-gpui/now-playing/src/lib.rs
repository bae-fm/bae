//! The now playing bar and the receivers it plays on.

mod cast_button;
mod cast_receiver_details;
mod cast_row;
mod now_playing_bar;
mod now_playing_bar_container;
mod play_pause;
mod playback_cast_pin;
mod playback_progress;
mod queue_add_badge;
mod queue_button;
mod storage_wait_arc;
mod track_button;
mod transport;
mod transport_controls;
mod volume_slider;

pub use cast_button::{CastControls, GpuiCastButton, GpuiCastPopover};
pub use cast_row::{CastReceiverAction, CastRowPlace, GpuiCastRows};
pub use now_playing_bar_container::GpuiNowPlayingBarContainer;
pub use play_pause::GpuiPlayPause;
pub use playback_cast_pin::{CastPinParts, GpuiPlaybackCastPin};
pub use playback_progress::GpuiPlaybackProgress;
pub use queue_add_badge::GpuiQueueAddBadge;
pub use queue_button::DropOnQueue;
pub use track_button::PlayingTrackMenu;
pub use transport::{GpuiTransport, SetPlaying, SetRepeatMode};
pub use volume_slider::GpuiVolumeSlider;
