//! What tests of the app share: the app's strings, the settle wait, the motion checks, a capture
//! of what a thread logs and bug reports that panic.

mod for_each_case;
mod logged;
#[cfg(debug_assertions)]
mod motion;
mod panicking_reporter;
#[cfg(debug_assertions)]
mod settle;
pub mod test_strings;

pub use logged::logged;
#[cfg(debug_assertions)]
pub use motion::{holds, next_frame, shares};
pub use panicking_reporter::panicking_bug_reports;
#[cfg(debug_assertions)]
pub use settle::{HeldCommand, Settling};
