//! Windows that interaction tests and scenes open, and what a person does to them.

#[cfg(debug_assertions)]
mod harness_window;
#[cfg(debug_assertions)]
mod window_step;

#[cfg(debug_assertions)]
pub use harness_window::{
    painted_elements, reader_field, reader_nodes, reader_selection, reader_text, HarnessWindow,
};
#[cfg(debug_assertions)]
pub use window_step::{click, WindowStep};
