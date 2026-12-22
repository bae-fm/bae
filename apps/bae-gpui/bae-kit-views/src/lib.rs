//! Shared components and views.

mod accent_picker;
mod alert;
mod button;
mod checkbox;
pub mod choice_group;
pub mod control;
mod divider;
mod eyebrow;
mod fast_value_glide;
pub mod focus;
mod item;
mod pasteboard;
mod progress;
mod section;
pub mod shot_elements;
mod spinner;
mod switch;
mod ticking_label;
mod visible_positions;

pub use accent_picker::GpuiAccentPicker;
pub use alert::{GpuiAlert, GpuiErrorDetails};
pub use button::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
pub use checkbox::GpuiCheckbox;
pub use divider::GpuiDivider;
pub use eyebrow::GpuiEyebrow;
pub use fast_value_glide::{FastValueGlide, GlideFrames};
pub use item::GpuiItem;
pub use pasteboard::Pasteboard;
pub use progress::{GpuiProgress, ProgressFill};
pub use section::{GpuiSection, SectionFooter};
pub use spinner::GpuiSpinner;
pub use switch::GpuiSwitch;
pub use ticking_label::TickingLabel;
pub use visible_positions::{VisibleData, VisiblePositions};

#[cfg(debug_assertions)]
pub mod test_work;
#[cfg(debug_assertions)]
pub mod view_work_counter;
