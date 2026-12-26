//! The apps' interface to the motion their screens share: the springs they
//! move on and the rectangle they place things with.
//!
//! The `test-hooks` feature adds what the apps' motion tests share: the record
//! of a display frame of a scrolled view and the checks that judge a run of
//! frames.

uniffi::setup_scaffolding!();

#[cfg(any(test, feature = "test-hooks"))]
mod frame;
#[cfg(any(test, feature = "test-hooks"))]
pub mod frame_checks;
mod rect;
mod spring;

#[cfg(test)]
mod frame_checks_tests;

#[cfg(any(test, feature = "test-hooks"))]
pub use frame::{BridgeFrame, BridgeFrameItem};
pub use rect::BridgeRect;
pub use spring::{bridge_spring_shape, BridgeSpring, BridgeSpringShape};
