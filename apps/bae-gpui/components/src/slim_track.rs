//! The slim track that the seek bar and the volume slider are dragged on.

use std::time::Instant;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics::warn_slider_value,
    line_clock::LineNow,
    playback_line::PlaybackLine,
    theme::{GpuiThemeColor, GpuiWindowTheme, ThemeOpacity},
    BridgeTrackBuffered, BridgeTrackSpan,
};
use bae_gpui_bae_kit_store::{FastValueArrival, FastValueGlide, LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{
    control::Control,
    playback_fill,
    shot_elements::{Role as ShotRole, Semantics},
    view_work_counter::ViewWorkCounter,
    GlideFrames, PixelWake,
};
use gpui::{
    accesskit::ActionData, canvas, div, fill, point, prelude::FluentBuilder, px, size,
    AccessibleAction, App, Bounds, ContentMask, Context, Entity, EventEmitter, FocusHandle, Hitbox,
    HitboxBehavior, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, WeakEntity, Window,
};

/// The drawn track's thickness.
const THICKNESS: Pixels = px(5.);
/// The height that takes a press, more than the drawn track so that a press near it counts.
const HEIGHT: Pixels = px(16.);
/// How far one step of a screen reader or an arrow key moves, in percent.
const STEP: f64 = 5.;

/// Where the track's fill is.
pub enum TrackLevel {
    /// The fill stands at this share of the track.
    Stands(f64),
    /// The fill moves along the line, as the clock reads it.
    Follows(PlaybackLine, LineNow),
}

/// What the person does to the track.
pub enum SlimTrackEvent {
    /// The share under the pointer, at the press and at each move to another share.
    Dragged(f64),
    /// The share that a drag, a screen reader or an arrow key ends on.
    Released(f64),
    /// A drag ended with no release, as when the track is disabled under it.
    Cancelled,
}

#[derive(Clone)]
struct HeldStretch {
    start: f64,
    end: f64,
    length: FastValueGlide,
}

impl HeldStretch {
    /// The stretch's length as a share of the track, as it shows at `now`.
    fn length_at(&self, now: Instant, reduced: bool) -> f32 {
        self.length.sample(now, reduced).expect("a held stretch has a length")
    }
}

/// A track with no knob: a press jumps to the pointer and a drag follows it. The owner says where
/// the fill is, and hears what the person does as [`SlimTrackEvent`]s.
pub struct GpuiSlimTrack {
    id: &'static str,
    label: SharedString,
    theme: Entity<GpuiWindowTheme>,
    focus: FocusHandle,
    level: TrackLevel,
    /// The share under the pointer while the person drags.
    drag: Option<f64>,
    enabled: bool,
    held: Vec<HeldStretch>,
    following: Option<ValueFollowing<BridgeTrackBuffered>>,
    fill_wake: PixelWake,
    held_frames: GlideFrames,
}

impl EventEmitter<SlimTrackEvent> for GpuiSlimTrack {}

impl GpuiSlimTrack {
    pub fn new(
        id: &'static str,
        label: SharedString,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            id,
            label,
            theme,
            focus: cx.focus_handle(),
            level: TrackLevel::Stands(0.),
            drag: None,
            enabled: true,
            held: Vec::new(),
            following: None,
            fill_wake: PixelWake::default(),
            held_frames: GlideFrames::default(),
        }
    }

    /// The track as a cached view across the width around it, so that a draw of the window
    /// renders it only when it changed.
    pub fn cached(track: &Entity<Self>) -> impl IntoElement {
        track.clone().cached(StyleRefinement::default().w_full().h(HEIGHT))
    }

    pub fn set_label(&mut self, label: SharedString, cx: &mut Context<Self>) {
        if self.label != label {
            self.label = label;
            cx.notify();
        }
    }

    /// A drag shows over this level until the person releases it.
    pub fn set_level(&mut self, level: TrackLevel, cx: &mut Context<Self>) {
        self.level = level;
        cx.notify();
    }

    /// A disabled track takes no press, and cancels a drag under way. An owner that
    /// stops drawing the track disables it, since no release would reach it.
    pub fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if !enabled && self.drag.take().is_some() {
            cx.emit(SlimTrackEvent::Cancelled);
        }
        if self.enabled != enabled {
            self.enabled = enabled;
            cx.notify();
        }
    }

    pub fn is_dragged(&self) -> bool {
        self.drag.is_some()
    }

    /// Show under the fill the parts of one track that `source` says are on this computer, or
    /// none with no source.
    pub fn hold(
        &mut self,
        source: Option<LatestSource<BridgeTrackBuffered>>,
        cx: &mut Context<Self>,
    ) {
        self.following = None;
        self.held.clear();
        cx.notify();
        let Some(source) = source else { return };
        let track = cx.weak_entity();
        let (current, following) = source.follow(move |value, cx| {
            if let Some(track) = track.upgrade() {
                track.update(cx, |track, cx| track.show_held(value, FastValueArrival::Pushed, cx));
            }
        });
        self.following = Some(following);
        self.show_held(current.as_ref(), FastValueArrival::Current, cx);
    }

    /// A stretch that starts where a shown one does is the same stretch: when it grew, a pushed
    /// value glides its end. A stretch that appears, goes or shrinks shows at once.
    fn show_held(
        &mut self,
        value: Option<&BridgeTrackBuffered>,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        let spans: &[BridgeTrackSpan] = value.map_or(&[], |value| &value.ranges);
        let now = cx.background_executor().now();
        let shown = std::mem::take(&mut self.held);
        self.held = spans
            .iter()
            .map(|span| {
                let earlier = shown.iter().find(|stretch| stretch.start == span.start);
                let mut length = earlier.map(|stretch| stretch.length.clone()).unwrap_or_default();
                if earlier.is_none_or(|stretch| stretch.end != span.end) {
                    let grew = earlier.is_some_and(|stretch| span.end > stretch.end);
                    let arrival = if grew { arrival } else { FastValueArrival::Current };
                    length.set(Some((span.end - span.start) as f32), arrival, now);
                }
                HeldStretch { start: span.start, end: span.end, length }
            })
            .collect();
        cx.notify();
    }

    /// The share the track shows now.
    fn share(&self, cx: &App) -> f64 {
        match (self.drag, &self.level) {
            (Some(share), _) | (None, &TrackLevel::Stands(share)) => share,
            (None, TrackLevel::Follows(line, now)) => playback_fill(line, now(), cx),
        }
    }

    /// The share to paint on a track `width` wide. While the fill follows its line, which a drag
    /// stops, the track also wakes at the fill's next pixel.
    fn paint_share(&mut self, width: Pixels, window: &Window, cx: &mut Context<Self>) -> f64 {
        let timeline = match (self.drag, &self.level) {
            (None, TrackLevel::Follows(line, now)) => Some((line, now())),
            _ => None,
        };
        let followed = self.fill_wake.paint(timeline, width, window, cx);
        followed.map_or_else(|| self.share(cx), f64::from)
    }

    /// Where each held stretch ends now, and whether one still glides.
    fn held_edges(&self, cx: &App) -> (Vec<f32>, bool) {
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        let edges = self
            .held
            .iter()
            .map(|stretch| stretch.start as f32 + stretch.length_at(now, reduced))
            .collect();
        (edges, self.held.iter().any(|stretch| stretch.length.is_moving(now, reduced)))
    }

    fn press(&mut self, share: f64, cx: &mut Context<Self>) {
        self.drag = Some(share);
        cx.emit(SlimTrackEvent::Dragged(share));
        cx.notify();
    }

    fn drag_to(&mut self, share: f64, cx: &mut Context<Self>) {
        if self.drag.is_some_and(|drag| drag != share) {
            self.press(share, cx);
        }
    }

    fn release(&mut self, share: f64, cx: &mut Context<Self>) {
        self.drag = None;
        cx.emit(SlimTrackEvent::Released(share));
        cx.notify();
    }

    /// Release at `percent` of the track, as a press there would.
    fn set_percent(&mut self, percent: f64, cx: &mut Context<Self>) {
        self.release((percent / 100.).clamp(0., 1.), cx);
    }

    fn step(&mut self, by: f64, cx: &mut Context<Self>) {
        self.set_percent((self.share(cx) * 100.).round() + by, cx);
    }

    fn paint(&self, hitbox: &Hitbox, share: f64, window: &mut Window, cx: &App) {
        let theme = self.theme.read(cx).theme();
        let bounds = hitbox.bounds;
        let bar = Bounds::new(
            bounds.origin + point(px(0.), (bounds.size.height - THICKNESS) / 2.),
            size(bounds.size.width, THICKNESS),
        );
        let radius = THICKNESS / 2.;
        window.paint_quad(fill(bar, theme.color(GpuiThemeColor::HAIRLINE)).corner_radii(radius));
        let now = cx.background_executor().now();
        let reduced = cx.reduce_motion();
        window.with_content_mask(Some(ContentMask { bounds: bar }), |window| {
            for stretch in &self.held {
                let length = stretch.length_at(now, reduced);
                let stretch = Bounds::new(
                    bar.origin + point(bar.size.width * stretch.start as f32, px(0.)),
                    size(bar.size.width * length, THICKNESS),
                );
                let color = theme.accent().opacity(ThemeOpacity::TINT_STRONG);
                window.paint_quad(fill(stretch, color).corner_radii(radius));
            }
            if share > 0. {
                let width = (bar.size.width * share as f32).max(THICKNESS);
                let played = Bounds::new(bar.origin, size(width, THICKNESS));
                window.paint_quad(fill(played, theme.accent()).corner_radii(radius));
            }
        });
    }
}

/// The share of the track under `x`.
fn share_at(x: Pixels, bounds: Bounds<Pixels>) -> f64 {
    f64::from((x - bounds.origin.x) / bounds.size.width).clamp(0., 1.)
}

/// Follow the pointer from a press on the track to its release, inside the track or outside it.
fn follow_pointer(track: WeakEntity<GpuiSlimTrack>, hitbox: Hitbox, window: &mut Window) {
    let bounds = hitbox.bounds;
    let pressed = track.clone();
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
        if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
            let share = share_at(event.position.x, bounds);
            pressed.update_unless_released(cx, |track, cx| track.press(share, cx));
        }
    });
    let moved = track.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase.bubble() {
            let share = share_at(event.position.x, bounds);
            moved.update_unless_released(cx, |track, cx| track.drag_to(share, cx));
        }
    });
    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
        if phase.bubble() && event.button == MouseButton::Left {
            let share = share_at(event.position.x, bounds);
            track.update_unless_released(cx, |track, cx| {
                if track.drag.is_some() {
                    track.release(share, cx);
                }
            });
        }
    });
}

impl Render for GpuiSlimTrack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let percent = (self.share(cx) * 100.).round();
        let (id, enabled) = (self.id, self.enabled);
        let track = cx.weak_entity();
        let bar = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                let Some(entity) = track.upgrade() else { return };
                let share =
                    entity.update(cx, |track, cx| track.paint_share(bounds.size.width, window, cx));
                let state = entity.read(cx);
                state.paint(&hitbox, share, window, cx);
                state.held_frames.paint_edges(
                    bounds.size.width,
                    track.clone(),
                    Self::held_edges,
                    window,
                    cx,
                );
                if enabled {
                    follow_pointer(track, hitbox, window);
                }
            },
        )
        .size_full();
        let control = Control::new(self.id, self.label.clone(), &self.focus).enabled(enabled);
        let view = control
            .element(div().w_full().h(HEIGHT).child(bar), Role::Slider, theme)
            .aria_numeric_value(percent)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value_step(STEP)
            .when(enabled, |view| {
                let [more, less, set, keys] = [(); 4].map(|()| cx.weak_entity());
                view.on_a11y_action(AccessibleAction::Increment, move |_, _, cx| {
                    more.update_unless_released(cx, |track, cx| track.step(STEP, cx));
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, _, cx| {
                    less.update_unless_released(cx, |track, cx| track.step(-STEP, cx));
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, _, cx| {
                    let Some(&ActionData::NumericValue(percent)) = data else {
                        warn_slider_value(id, data);
                        return;
                    };
                    set.update_unless_released(cx, |track, cx| track.set_percent(percent, cx));
                })
                .on_key_down(move |event, _, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let by = match event.keystroke.key.as_str() {
                        "right" | "up" => STEP,
                        "left" | "down" => -STEP,
                        _ => return,
                    };
                    keys.update_unless_released(cx, |track, cx| track.step(by, cx));
                    cx.stop_propagation();
                })
            });
        let mut semantics = Semantics::new(ShotRole::Slider, "Slider");
        semantics.enabled = enabled;
        semantics.label = Some(self.label.to_string());
        semantics.value = Some(percent.to_string());
        control.state(view).observed(semantics, cx)
    }
}
