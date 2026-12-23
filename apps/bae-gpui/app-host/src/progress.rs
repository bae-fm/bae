//! A view whose edge glides to each fraction of a task it is given.

use bae_gpui_bae_kit_store::{FastValueArrival, FastValueGlide};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GlideFrames};
use gpui::{canvas, fill, px, rgb, size, Bounds, Context, IntoElement, Render, Styled, Window};

#[derive(Default)]
pub struct Progress {
    model: FastValueGlide,
    frames: GlideFrames,
}

impl Progress {
    pub fn deliver(&mut self, fraction: f32, cx: &mut Context<Self>) {
        self.present(Some(fraction), cx);
    }

    pub fn present(&mut self, fraction: Option<f32>, cx: &mut Context<Self>) {
        let arrival =
            if cx.reduce_motion() { FastValueArrival::Current } else { FastValueArrival::Pushed };
        self.model.set(fraction, arrival, cx.background_executor().now());
        cx.notify();
    }

    pub fn model(&self) -> Option<&FastValueGlide> {
        Some(&self.model)
    }
}

impl Render for Progress {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        let fraction = self.model.sample(now, reduced);
        let moving = self.model.is_moving(now, reduced);
        let view = cx.weak_entity();
        let frames = self.frames.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                if let Some(fraction) = fraction {
                    let width = bounds.size.width * fraction;
                    window.paint_quad(fill(
                        Bounds::new(bounds.origin, size(width, bounds.size.height)),
                        rgb(0xff8e35),
                    ));
                }
                frames.paint(
                    bounds.size.width,
                    fraction,
                    moving,
                    view,
                    Progress::model,
                    window,
                    cx,
                );
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .w(px(100.))
        .h(px(2.))
    }
}
