//! The app's progress ring: the Activity button's, a file's transfer in the Storage manager,
//! the import list's identification and a counted wait that names no amount.

use std::f32::consts::TAU;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme};
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_store::{
    FastValueArrival, FastValueGlide, LatestSource, RingShare, ValueFollowing,
};
use bae_gpui_bae_kit_views::{
    turning, view_work_counter::ViewWorkCounter, GlideFrames, MotionSettings,
};
use gpui::{
    canvas, div, px, svg, App, AppContext, Context, Entity, IntoElement, LineCap, ParentElement,
    Pixels, Point, Render, Rgba, StrokeOptions, Styled, Window,
};

use crate::paint_arc;

/// The box the ring draws in.
pub const PROGRESS_RING_SIDE: Pixels = px(16.);
const RADIUS: f32 = 6.25;
const WIDTH: f32 = 1.75;
/// The turning arc: a quarter of the ring's circle, from the top.
const ARC_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round"><path d="M8 1.75A6.25 6.25 0 0 1 14.25 8"/></svg>"#;

/// A ring of a hairline track and, over it, an accent stroke with round ends that fills
/// clockwise from the top as far as a share, or an arc of a quarter that turns.
pub struct GpuiProgressRing {
    motion: FastValueGlide,
    frames: GlideFrames,
    theme: Entity<GpuiWindowTheme>,
    /// The stream the ring follows, under the source that names its key.
    following: Option<(LatestSource<f64>, ValueFollowing<f64>)>,
    /// The share the ring shows; `None` while it is empty or turns.
    share: Option<f32>,
    turns_without_share: bool,
    /// Whether the ring stands on a highlighted line, which it draws on in the colour of the
    /// words there.
    on_highlight: bool,
}

impl GpuiProgressRing {
    pub fn new(theme: Entity<GpuiWindowTheme>, cx: &mut Context<Self>) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            motion: FastValueGlide::default(),
            frames: GlideFrames::default(),
            theme,
            following: None,
            share: None,
            turns_without_share: false,
            on_highlight: false,
        }
    }

    /// A ring whose arc turns until it is shown something else.
    pub fn turning_ring(theme: Entity<GpuiWindowTheme>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let mut ring = Self::new(theme, cx);
            ring.show(RingShare::Turning, cx);
            ring
        })
    }

    /// A ring for a highlighted line, which fills in the colour of the words on the highlight
    /// where another fills in the accent.
    pub fn on_highlight(theme: Entity<GpuiWindowTheme>, cx: &mut Context<Self>) -> Self {
        Self { on_highlight: true, ..Self::new(theme, cx) }
    }

    /// Show `content`. A stream the ring already follows shows each value it hands the ring.
    pub fn show(&mut self, content: RingShare, cx: &mut Context<Self>) {
        match content {
            RingShare::Followed { source, turns_without_share } => {
                let changed = self.turns_without_share != turns_without_share;
                self.turns_without_share = turns_without_share;
                if self.following.as_ref().is_some_and(|(followed, _)| followed.is_same(&source)) {
                    if changed {
                        cx.notify();
                    }
                    return;
                }
                self.follow(source, cx);
            }
            RingShare::Fixed(share) => {
                let shown = Some(share.clamp(0., 1.) as f32);
                if self.following.is_none() && !self.turns_without_share && self.share == shown {
                    return;
                }
                self.following = None;
                self.turns_without_share = false;
                self.set(Some(share), FastValueArrival::Current, cx);
            }
            RingShare::Turning => {
                if self.following.is_none() && self.turns() {
                    return;
                }
                self.following = None;
                self.turns_without_share = true;
                self.set(None, FastValueArrival::Current, cx);
            }
        }
    }

    /// Show the share of a step its owner follows: a share the ring glides to as it `arrival`s,
    /// and none for a step that counts nothing, whose arc turns.
    pub(crate) fn show_step(
        &mut self,
        share: Option<f64>,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        self.following = None;
        self.turns_without_share = true;
        self.set(share, arrival, cx);
    }

    /// Show each share `source` hands the ring, and no longer those of a stream it followed.
    fn follow(&mut self, source: LatestSource<f64>, cx: &mut Context<Self>) {
        self.following = None;
        let ring = cx.weak_entity();
        let (current, following) = source.follow(move |share, cx| {
            // A released ring is no longer on screen.
            ring.update_unless_released(cx, |ring, cx| {
                ring.set(share.copied(), FastValueArrival::Pushed, cx)
            });
        });
        self.following = Some((source, following));
        self.set(current, FastValueArrival::Current, cx);
    }

    fn set(&mut self, share: Option<f64>, arrival: FastValueArrival, cx: &mut Context<Self>) {
        let arrival = if cx.reduce_motion() { FastValueArrival::Current } else { arrival };
        self.share = share.map(|share| share.clamp(0., 1.) as f32);
        self.motion.set(self.share, arrival, cx.background_executor().now());
        cx.notify();
    }

    /// Whether the ring's arc turns in place of a share.
    pub fn turns(&self) -> bool {
        self.turns_without_share && self.share.is_none()
    }

    fn glide(&self) -> Option<&FastValueGlide> {
        Some(&self.motion)
    }
}

impl Render for GpuiProgressRing {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let fill =
            if self.on_highlight { theme.color(GpuiThemeColor::ON_FILL) } else { theme.accent() };
        let fixed = MotionSettings::holds_still(window, cx);
        let now = cx.background_executor().now();
        let share = self.motion.sample(now, fixed);
        let moving = self.motion.is_moving(now, fixed);
        let (view, frames) = (cx.weak_entity(), self.frames.clone());
        let painted = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = bounds.size.width / PROGRESS_RING_SIDE;
                paint_ring(bounds.center(), scale, share, theme, fill, window);
                let circumference = px(TAU * RADIUS * scale);
                frames.paint(circumference, share, moving, view, Self::glide, window, cx);
            },
        )
        .size(PROGRESS_RING_SIDE);
        let ring = div().relative().size(PROGRESS_RING_SIDE).flex_none().child(painted);
        if !self.turns() {
            return ring;
        }
        let arc = svg().data(ARC_SVG).size(PROGRESS_RING_SIDE).text_color(fill);
        ring.child(div().absolute().top_0().left_0().child(turning(arc, window, cx)))
    }
}

/// Paints the ring's track and, over it, as much of the circle as `share` of the whole.
fn paint_ring(
    center: Point<Pixels>,
    scale: f32,
    share: Option<f32>,
    theme: GpuiTheme,
    fill: Rgba,
    window: &mut Window,
) {
    let radius = px(RADIUS * scale);
    let stroke = StrokeOptions { line_width: WIDTH * scale, ..Default::default() };
    paint_arc(center, radius, 1., stroke, theme.color(GpuiThemeColor::HAIRLINE), window);
    if let Some(share) = share.filter(|share| *share > 0.) {
        let rounded = StrokeOptions { line_cap: LineCap::Round, ..stroke };
        paint_arc(center, radius, share, rounded, fill, window);
    }
}
