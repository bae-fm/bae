//! The desktop design system components and views that screens share.

mod back_button;
mod close_button;
mod copy_text;
mod disclosure;
mod facts_grid;
mod icon_button;
mod line_cut;
mod note;
mod picture_choice;
mod radio;
mod segmented_control;
mod selectable_text;
mod settings_box;
mod step;
mod stepper;
mod window;

pub use back_button::GpuiBackButton;
pub use close_button::GpuiCloseButton;
pub use copy_text::GpuiCopyText;
pub use disclosure::GpuiDisclosure;
pub use facts_grid::{GpuiFact, GpuiFactsGrid};
pub use icon_button::{GpuiIconButton, IconButtonLook};
pub use line_cut::LineCut;
pub use note::GpuiNote;
pub use picture_choice::GpuiPictureChoice;
pub use radio::GpuiRadio;
pub use segmented_control::{GpuiSegmentedControl, Segment};
pub use selectable_text::SelectableText;
pub use settings_box::{BoxRow, GpuiBox};
pub use step::{GpuiStep, GpuiStepActions};
pub use stepper::GpuiStepper;
pub use window::{GpuiWindow, WindowFrame, WindowToolbar};
