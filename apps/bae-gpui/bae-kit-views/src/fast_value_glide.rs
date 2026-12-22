use std::time::{Duration, Instant};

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
    pub fn set(&mut self, to: Option<f32>, snap: bool, now: Instant) {
        let from = self.sample(now, false);
        if self.target == to && !snap {
            return;
        }
        self.motion = match (from, to) {
            (Some(from), Some(to)) if !snap && from > 0. && to > 0. && to < 1. && from != to => {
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

use std::{cell::Cell, rc::Rc};

use gpui::{App, Pixels, WeakEntity, Window};

#[derive(Default, Clone, Copy)]
struct Frame {
    pending: bool,
    width: f32,
    edge: Option<f32>,
}

/// The scheduled frame sample for a progress leaf.
#[derive(Clone, Default)]
pub struct GlideFrames(Rc<Cell<Frame>>);

impl GlideFrames {
    pub fn paint<T: 'static>(
        &self,
        width: Pixels,
        fraction: Option<f32>,
        moving: bool,
        view: WeakEntity<T>,
        glide: fn(&T) -> Option<&FastValueGlide>,
        window: &Window,
        cx: &App,
    ) {
        let width = f32::from(width) * window.scale_factor();
        self.0.set(Frame {
            pending: self.0.get().pending,
            width,
            edge: physical_edge(fraction, width),
        });
        if moving {
            self.schedule(view, glide, window, cx);
        }
    }

    fn schedule<T: 'static>(
        &self,
        view: WeakEntity<T>,
        glide: fn(&T) -> Option<&FastValueGlide>,
        window: &Window,
        cx: &App,
    ) {
        let mut frame = self.0.get();
        if frame.pending {
            return;
        }
        frame.pending = true;
        self.0.set(frame);
        let frames = self.clone();
        let sample = move |window: &mut Window, cx: &mut App| {
            let mut frame = frames.0.get();
            frame.pending = false;
            frames.0.set(frame);
            let Some(entity) = view.upgrade() else { return };
            let Some(glide_model) = glide(entity.read(cx)) else { return };
            let now = cx.background_executor().now();
            let reduced = cx.reduce_motion();
            let edge = physical_edge(glide_model.sample(now, reduced), frame.width);
            if edge != frame.edge {
                cx.notify(entity.entity_id());
            } else if glide_model.is_moving(now, reduced) {
                frames.schedule(view, glide, window, cx);
            }
        };
        #[cfg(debug_assertions)]
        if cx.has_global::<crate::test_work::TestWork>() {
            crate::test_work::TestWork::next_frame(window, cx, "Sample the progress edge", sample);
            return;
        }
        window.on_next_frame(sample);
    }
}

fn physical_edge(fraction: Option<f32>, width: f32) -> Option<f32> {
    fraction.map(|fraction| (fraction * width).round())
}
