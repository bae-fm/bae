use std::time::{Duration, Instant};

use crate::FastValueArrival;

const GLIDE: Duration = Duration::from_millis(250);

/// Keep the presentation of one normalized progress value.
#[derive(Clone, Default)]
pub struct FastValueGlide {
    target: Option<f32>,
    motion: Option<Motion>,
}

#[derive(Clone)]
struct Motion {
    start: Instant,
    from: f32,
}

impl FastValueGlide {
    /// Take a new value: a pushed one glides there from what shows now when both ends are a
    /// part of the whole, and any other shows at once.
    pub fn set(&mut self, to: Option<f32>, arrival: FastValueArrival, now: Instant) {
        let from = self.sample(now, false);
        let pushed = arrival == FastValueArrival::Pushed;
        if self.target == to && pushed {
            return;
        }
        self.motion = match (from, to) {
            (Some(from), Some(to)) if pushed && from > 0. && to > 0. && to < 1. && from != to => {
                Some(Motion { start: now, from })
            }
            _ => None,
        };
        self.target = to;
    }

    pub fn sample(&self, now: Instant, reduce_motion: bool) -> Option<f32> {
        let target = self.target?;
        let Some(motion) = &self.motion else { return Some(target) };
        if reduce_motion {
            return Some(target);
        }
        let phase = (now.saturating_duration_since(motion.start).as_secs_f32()
            / GLIDE.as_secs_f32())
        .min(1.);
        Some(motion.from + (target - motion.from) * phase)
    }

    pub fn is_moving(&self, now: Instant, reduce_motion: bool) -> bool {
        !reduce_motion
            && self
                .motion
                .as_ref()
                .is_some_and(|motion| now.saturating_duration_since(motion.start) < GLIDE)
    }
}
