//! Windows that interaction tests open.

#[cfg(debug_assertions)]
mod harness_window;

#[cfg(debug_assertions)]
pub use harness_window::{painted_elements, HarnessWindow};
