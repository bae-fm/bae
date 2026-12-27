//! What the motion tests share: stepping a window one display frame at a time,
//! and how far a spring has gone at each frame.

use std::time::Duration;

use bae_gpui_bae_kit::BridgeSpring;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::spring_config;
use gpui::{SpringState, VisualTestContext};

/// Fail with each problem a check of a motion's frames found.
#[track_caller]
pub fn holds(problems: Vec<String>) {
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Show the window's next frame, `interval` after the one before. Whether
/// anything had asked for that frame.
pub fn next_frame(window: &mut VisualTestContext, interval: Duration) -> bool {
    window.executor().advance_clock(interval);
    let asked = window.update(|window, cx| {
        let callbacks = window.simulate_next_frame(cx);
        ViewWorkCounter::callbacks(window, cx, callbacks);
        callbacks > 0
    });
    window.run_until_parked();
    asked
}

/// How far along its way `spring` has gone at each of `frames` frames at 60 Hz,
/// the first being one frame after the spring began.
pub fn shares(spring: BridgeSpring, frames: usize) -> Vec<f64> {
    let start = SpringState { position: 1., velocity: 0. };
    let spring = spring_config(spring);
    (1..=frames)
        .map(|frame| 1. - f64::from(spring.step(start, 0., frame as f32 / 60.).position))
        .collect()
}
