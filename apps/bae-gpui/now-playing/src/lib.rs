//! The now playing bar and the receivers it plays on.

mod cast_button;
mod cast_receiver_details;
mod cast_row;
mod play_pause;
mod playback_cast_pin;
mod playback_progress;
mod storage_wait_arc;
mod transport;
mod volume_slider;

pub use cast_button::{CastControls, GpuiCastButton, GpuiCastPopover};
pub use cast_row::{CastReceiverAction, CastRowPlace, GpuiCastRows};
pub use play_pause::GpuiPlayPause;
pub use playback_cast_pin::{CastPinParts, GpuiPlaybackCastPin};
pub use playback_progress::GpuiPlaybackProgress;
pub use transport::{GpuiTransport, SetPlaying, SetRepeatMode};
pub use volume_slider::GpuiVolumeSlider;
