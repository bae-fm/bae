//! Shared components and views.

mod accent_picker;
mod alert;
mod button;
mod checkbox;
pub mod choice_group;
pub mod control;
mod countdown_timeline;
mod divider;
mod error_details;
mod error_line;
mod eyebrow;
mod fast_value_glide;
pub mod focus;
mod heart;
mod item;
mod logo;
mod logo_motion;
mod modal_overlay;
mod motion_settings;
mod pasteboard;
mod progress_indicator;
mod section;
pub mod shot_elements;
mod spinner;
mod stars;
mod status_chip;
mod status_glyph;
mod switch;
mod ticking_label;
mod visible_positions;

pub use accent_picker::GpuiAccentPicker;
pub use alert::{AlertButtonRole, GpuiAlert, GpuiAlertButton};
pub use button::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
pub use checkbox::GpuiCheckbox;
pub use countdown_timeline::CountdownTimeline;
pub use divider::GpuiDivider;
pub use error_details::{GpuiErrorDetails, GpuiErrorDetailsText};
pub use error_line::GpuiErrorLine;
pub use eyebrow::GpuiEyebrow;
pub use fast_value_glide::{FastValueGlide, GlideFrames};
pub use heart::Heart;
pub use item::GpuiItem;
pub use logo::Logo;
pub use logo_motion::LogoPose;
pub use modal_overlay::{face_shadow, modal_overlay};
pub use motion_settings::MotionSettings;
pub use pasteboard::Pasteboard;
pub use progress_indicator::progress_indicator;
pub use section::{GpuiSection, SectionFooter};
pub use spinner::GpuiSpinner;
pub use stars::Stars;
pub use status_chip::StatusChip;
pub use status_glyph::StatusGlyph;
pub use switch::GpuiSwitch;
pub use ticking_label::TickingLabel;
pub use visible_positions::{VisibleData, VisiblePositions};

#[cfg(debug_assertions)]
pub mod test_work;
#[cfg(debug_assertions)]
pub mod view_work_counter;
