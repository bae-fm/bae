use std::f32::consts::TAU;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme};
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_store::{FastValueArrival, FastValueGlide, LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GlideFrames, MotionSettings};
use bae_gpui_components::paint_arc;
use gpui::{
    canvas, px, Context, Entity, IntoElement, Pixels, Point, Render, StrokeOptions, Styled, Window,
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
            ring.update_unless_released(cx, |ring, cx| {
                ring.show(share.copied(), FastValueArrival::Pushed, cx)
            });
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
        let fixed = MotionSettings::holds_still(window, cx);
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
    let radius = px(RADIUS * scale);
    let stroke = StrokeOptions { line_width: WIDTH * scale, ..Default::default() };
    paint_arc(center, radius, 1., stroke, theme.color(GpuiThemeColor::HAIRLINE), window);
    if let Some(share) = share.filter(|share| *share > 0.) {
        paint_arc(center, radius, share, stroke, theme.accent(), window);
    }
}
