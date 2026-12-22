//! Shared components and views.

mod accent_picker;
mod alert;
mod button;
mod checkbox;
pub mod choice_group;
pub mod control;
pub mod focus;
pub mod shot_elements;
mod spinner;
mod switch;

pub use accent_picker::GpuiAccentPicker;
pub use alert::{GpuiAlert, GpuiErrorDetails};
pub use button::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
pub use checkbox::GpuiCheckbox;
pub use spinner::GpuiSpinner;
pub use switch::GpuiSwitch;

#[cfg(debug_assertions)]
pub mod test_work;
#[cfg(debug_assertions)]
pub mod view_work_counter;
