//! The calls a view makes to count its work in a debug interaction window. A
//! release build counts nothing.

#[cfg(debug_assertions)]
mod recorded;
#[cfg(not(debug_assertions))]
mod uncounted;

#[cfg(debug_assertions)]
pub use recorded::{ViewWorkCounter, WindowWork};
#[cfg(not(debug_assertions))]
pub use uncounted::ViewWorkCounter;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ElementWork {
    Layout,
    Shaping,
    Upload,
    Paint,
}
