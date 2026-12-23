use std::time::{Duration, Instant};

use bae_gpui_bae_kit_store::FastValueArrival;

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

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::playback_line::PlaybackLine;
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
        self.paint_sampled(
            width,
            fraction,
            moving,
            view,
            move |view, cx| {
                let glide = glide(view)?;
                let now = cx.background_executor().now();
                let reduced = cx.reduce_motion();
                Some((glide.sample(now, reduced), glide.is_moving(now, reduced)))
            },
            window,
            cx,
        );
    }

    /// Return the fill to paint and schedule the next sample when the line moves.
    pub fn paint_playback<T: 'static>(
        &self,
        width: Pixels,
        view: WeakEntity<T>,
        timeline: for<'a> fn(&'a T, &App) -> Option<(&'a PlaybackLine, i64)>,
        window: &Window,
        cx: &App,
    ) -> Option<f32> {
        let sample = move |view: &T, cx: &App| {
            let (line, now_ms) = timeline(view, cx)?;
            if cx.reduce_motion() {
                return Some((Some(line.fill_at(line.at_ms) as f32), false));
            }
            let (fill, moving) = line.fill_sample(now_ms);
            Some((Some(fill as f32), moving))
        };
        let (fraction, moving) =
            view.upgrade().and_then(|view| sample(view.read(cx), cx)).unwrap_or((None, false));
        self.paint_sampled(width, fraction, moving, view, sample, window, cx);
        fraction
    }

    fn paint_sampled<T: 'static>(
        &self,
        width: Pixels,
        fraction: Option<f32>,
        moving: bool,
        view: WeakEntity<T>,
        sample: impl Fn(&T, &App) -> Option<(Option<f32>, bool)> + Copy + 'static,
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
            self.schedule(view, sample, window, cx);
        }
    }

    fn schedule<T: 'static>(
        &self,
        view: WeakEntity<T>,
        model_sample: impl Fn(&T, &App) -> Option<(Option<f32>, bool)> + Copy + 'static,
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
            let Some((fraction, moving)) = model_sample(entity.read(cx), cx) else { return };
            let edge = physical_edge(fraction, frame.width);
            if edge != frame.edge {
                cx.notify(entity.entity_id());
            } else if moving {
                frames.schedule(view, model_sample, window, cx);
            }
        };
        on_next_frame(window, cx, "Sample the progress edge", sample);
    }
}

/// Run `callback` on the window's next frame. An interaction test waits for the
/// frame.
#[cfg(debug_assertions)]
fn on_next_frame(
    window: &Window,
    cx: &App,
    key: &'static str,
    callback: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    crate::test_work::TestWork::next_frame(window, cx, key, callback);
}

/// Run `callback` on the window's next frame.
#[cfg(not(debug_assertions))]
fn on_next_frame(
    window: &Window,
    _: &App,
    _: &'static str,
    callback: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window.on_next_frame(callback);
}

fn physical_edge(fraction: Option<f32>, width: f32) -> Option<f32> {
    fraction.map(|fraction| (fraction * width).round())
}
