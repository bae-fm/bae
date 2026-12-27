//! The tests' waits and readers.

#[cfg(debug_assertions)]
mod motion;
#[cfg(debug_assertions)]
mod settle;

#[cfg(debug_assertions)]
pub use motion::{holds, next_frame, shares};
#[cfg(debug_assertions)]
pub use settle::{HeldCommand, Settling};
