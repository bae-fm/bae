use std::f32::consts::{PI, TAU};

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme};
use bae_gpui_bae_kit_store::{FastValueArrival, FastValueGlide, LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GlideFrames, MotionSettings};
use gpui::{
    canvas, point, px, Context, Entity, IntoElement, PathBuilder, Pixels, Point, Render, Rgba,
    Styled, Window,
};

/// The box the ring draws in.
pub(crate) const RING_SIDE: Pixels = px(16.);
const RADIUS: f32 = 6.;
const WIDTH: f32 = 2.;

/// A ring that fills clockwise from the top as far as one file's transfer has come. The stream
/// hands it each new share of the file, which the ring glides to.
pub struct GpuiProgressRing {
    motion: FastValueGlide,
    frames: GlideFrames,
    theme: Entity<GpuiWindowTheme>,
    following: Option<ValueFollowing<f64>>,
}

impl GpuiProgressRing {
    pub fn new(theme: Entity<GpuiWindowTheme>, cx: &mut Context<Self>) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            motion: FastValueGlide::default(),
            frames: GlideFrames::default(),
            theme,
            following: None,
        }
    }

    /// Show each share `source` hands the ring, and no longer those of a file it followed.
    pub fn follow(&mut self, source: &LatestSource<f64>, cx: &mut Context<Self>) {
        self.following = None;
        let ring = cx.weak_entity();
        let (current, following) = source.follow(move |share, cx| {
            // A released ring is no longer on screen.
            drop(
                ring.update(cx, |ring, cx| ring.show(share.copied(), FastValueArrival::Pushed, cx)),
            );
        });
        self.following = Some(following);
        self.show(current, FastValueArrival::Current, cx);
    }

    /// Fill the ring as far as `share` of the file, or leave it empty while no share is known.
    pub fn show(&mut self, share: Option<f64>, arrival: FastValueArrival, cx: &mut Context<Self>) {
        let arrival = if cx.reduce_motion() { FastValueArrival::Current } else { arrival };
        let share = share.map(|share| share.clamp(0., 1.) as f32);
        self.motion.set(share, arrival, cx.background_executor().now());
        cx.notify();
    }

    fn glide(&self) -> Option<&FastValueGlide> {
        Some(&self.motion)
    }
}

impl Render for GpuiProgressRing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let fixed = cx.reduce_motion() || MotionSettings::for_window(window, cx).is_fixed();
        let now = cx.background_executor().now();
        let share = self.motion.sample(now, fixed);
        let moving = self.motion.is_moving(now, fixed);
        let (view, frames) = (cx.weak_entity(), self.frames.clone());
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = bounds.size.width / RING_SIDE;
                paint_ring(bounds.center(), scale, share, theme, window);
                let circumference = px(TAU * RADIUS * scale);
                frames.paint(circumference, share, moving, view, Self::glide, window, cx);
            },
        )
        .size(RING_SIDE)
        .flex_none()
    }
}

/// Paints the ring's track and, over it, as much of the circle as `share` of the whole.
fn paint_ring(
    center: Point<Pixels>,
    scale: f32,
    share: Option<f32>,
    theme: GpuiTheme,
    window: &mut Window,
) {
    paint_arc(center, scale, 1., theme.color(GpuiThemeColor::HAIRLINE), window);
    if let Some(share) = share.filter(|share| *share > 0.) {
        paint_arc(center, scale, share, theme.accent(), window);
    }
}

/// Paints `share` of the ring's circle, clockwise from its top.
fn paint_arc(center: Point<Pixels>, scale: f32, share: f32, color: Rgba, window: &mut Window) {
    let radius = RADIUS * scale;
    let radii = point(px(radius), px(radius));
    let at = |part: f32| {
        let angle = TAU * part - PI / 2.;
        center + point(px(radius * angle.cos()), px(radius * angle.sin()))
    };
    let mut path = PathBuilder::stroke(px(WIDTH * scale));
    path.move_to(at(0.));
    // One arc cannot close a circle, so a full one is drawn as two halves.
    if share >= 1. {
        path.arc_to(radii, px(0.), false, true, at(0.5));
        path.arc_to(radii, px(0.), false, true, at(1.));
    } else {
        path.arc_to(radii, px(0.), share > 0.5, true, at(share));
    }
    window.paint_path(path.build().expect("an arc with two ends forms a path"), color);
}
