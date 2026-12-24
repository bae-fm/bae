//! Offscreen rendering and element records for GPUI shots.

#[cfg(target_os = "linux")]
mod capture;
#[cfg(target_os = "linux")]
mod elements;
mod selection;
#[cfg(all(test, target_os = "linux"))]
mod sprite_edge_tests;

#[cfg(target_os = "linux")]
pub use capture::{
    bundled_text_system, component_settle, headless_context, BaeShotLook, CapturedShot,
    ShotRenderer,
};
pub use selection::{BoardSize, CapturePlan, Scene, Shard};
