//! The tests' waits and readers.

mod logged;
#[cfg(debug_assertions)]
mod motion;
#[cfg(debug_assertions)]
mod settle;

pub use logged::logged;
#[cfg(debug_assertions)]
pub use motion::{holds, next_frame, shares};
#[cfg(debug_assertions)]
pub use settle::{HeldCommand, Settling};
