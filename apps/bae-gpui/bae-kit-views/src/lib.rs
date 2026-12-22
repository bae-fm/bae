//! Shared components and views.

mod accent_picker;
mod alert;
mod button;
mod checkbox;
pub mod choice_group;
pub mod control;
mod fast_value_glide;
pub mod focus;
mod progress;
pub mod shot_elements;
mod spinner;
mod step;
mod switch;
mod visible_positions;

pub use accent_picker::GpuiAccentPicker;
pub use alert::{GpuiAlert, GpuiErrorDetails};
pub use button::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
pub use checkbox::GpuiCheckbox;
pub use fast_value_glide::{FastValueGlide, GlideFrames};
pub use progress::{GpuiProgress, ProgressFill};
pub use spinner::GpuiSpinner;
pub use step::{GpuiStep, GpuiStepActions};
pub use switch::GpuiSwitch;
pub use visible_positions::{VisibleData, VisiblePositions};

#[cfg(debug_assertions)]
pub mod test_work;
#[cfg(debug_assertions)]
pub mod view_work_counter;
