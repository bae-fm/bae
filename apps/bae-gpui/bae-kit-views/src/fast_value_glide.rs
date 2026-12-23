use std::{cell::RefCell, rc::Rc};

use crate::next_frame::on_next_frame;
use bae_gpui_bae_kit::playback_line::PlaybackLine;
use bae_gpui_bae_kit_store::FastValueGlide;
use gpui::{App, Pixels, WeakEntity, Window};

#[derive(Default)]
struct Frame {
    pending: bool,
    width: f32,
    edges: Vec<f32>,
}

/// The share of its track that `line` fills at `now_ms`, and whether the fill then moves on.
/// With reduced motion it stands where the line says it was.
pub fn playback_fill(line: &PlaybackLine, now_ms: i64, cx: &App) -> (f64, bool) {
    if cx.reduce_motion() {
        return (line.fill_at(line.at_ms), false);
    }
    line.fill_sample(now_ms)
}

/// The scheduled frame sample for a progress leaf.
#[derive(Clone, Default)]
pub struct GlideFrames(Rc<RefCell<Frame>>);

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
            fraction.as_slice(),
            moving,
            view,
            move |view, cx| {
                let glide = glide(view)?;
                let now = cx.background_executor().now();
                let reduced = cx.reduce_motion();
                Some((
                    glide.sample(now, reduced).into_iter().collect(),
                    glide.is_moving(now, reduced),
                ))
            },
            window,
            cx,
        );
    }

    /// Schedule the next sample of a view that draws several edges, while one of them moves.
    /// `sample` gives each edge as a share of `width`, and whether any of them moves.
    pub fn paint_edges<T: 'static>(
        &self,
        width: Pixels,
        view: WeakEntity<T>,
        sample: fn(&T, &App) -> (Vec<f32>, bool),
        window: &Window,
        cx: &App,
    ) {
        let Some((edges, moving)) = view.upgrade().map(|view| sample(view.read(cx), cx)) else {
            return;
        };
        self.paint_sampled(
            width,
            &edges,
            moving,
            view,
            move |view, cx| Some(sample(view, cx)),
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
        let fill = move |view: &T, cx: &App| {
            let (line, now_ms) = timeline(view, cx)?;
            let (fill, moving) = playback_fill(line, now_ms, cx);
            Some((fill as f32, moving))
        };
        let shown = view.upgrade().and_then(|view| fill(view.read(cx), cx));
        let fraction = shown.map(|(fraction, _)| fraction);
        self.paint_sampled(
            width,
            fraction.as_slice(),
            shown.is_some_and(|(_, moving)| moving),
            view,
            move |view, cx| fill(view, cx).map(|(fraction, moving)| (vec![fraction], moving)),
            window,
            cx,
        );
        fraction
    }

    fn paint_sampled<T: 'static>(
        &self,
        width: Pixels,
        fractions: &[f32],
        moving: bool,
        view: WeakEntity<T>,
        sample: impl Fn(&T, &App) -> Option<(Vec<f32>, bool)> + Copy + 'static,
        window: &Window,
        cx: &App,
    ) {
        let width = f32::from(width) * window.scale_factor();
        {
            let mut frame = self.0.borrow_mut();
            frame.width = width;
            frame.edges = physical_edges(fractions, width);
        }
        if moving {
            self.schedule(view, sample, window, cx);
        }
    }

    fn schedule<T: 'static>(
        &self,
        view: WeakEntity<T>,
        model_sample: impl Fn(&T, &App) -> Option<(Vec<f32>, bool)> + Copy + 'static,
        window: &Window,
        cx: &App,
    ) {
        if std::mem::replace(&mut self.0.borrow_mut().pending, true) {
            return;
        }
        let frames = self.clone();
        let sample = move |window: &mut Window, cx: &mut App| {
            frames.0.borrow_mut().pending = false;
            let Some(entity) = view.upgrade() else { return };
            let Some((fractions, moving)) = model_sample(entity.read(cx), cx) else { return };
            let reached = {
                let frame = frames.0.borrow();
                physical_edges(&fractions, frame.width) != frame.edges
            };
            if reached {
                cx.notify(entity.entity_id());
            } else if moving {
                frames.schedule(view, model_sample, window, cx);
            }
        };
        on_next_frame(window, cx, "Sample the progress edge", sample);
    }
}

fn physical_edges(fractions: &[f32], width: f32) -> Vec<f32> {
    fractions.iter().map(|fraction| (fraction * width).round()).collect()
}
