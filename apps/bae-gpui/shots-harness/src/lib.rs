//! Offscreen rendering and element records for GPUI shots.

#[cfg(target_os = "linux")]
mod capture;
#[cfg(target_os = "linux")]
mod elements;
mod selection;

#[cfg(target_os = "linux")]
pub use capture::{component_settle, BaeShotLook, CapturedShot, ShotRenderer};
pub use selection::{BoardSize, CapturePlan, Scene, Shard};
