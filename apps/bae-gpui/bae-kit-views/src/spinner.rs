use std::{
    f32::consts::TAU,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use gpui::{
    canvas, div, point, px, App, IntoElement, LineCap, ParentElement, PathBuilder, PathStyle,
    Pixels, RenderOnce, Rgba, SharedString, StrokeOptions, Styled, Task, Window,
};

use crate::{progress_indicator, shot_elements::shown_text, MotionSettings};

const SPOKES: usize = 8;
const STEP: Duration = Duration::from_millis(100);
const REDUCED_STEP: Duration = Duration::from_millis(300);
const SIDE: Pixels = px(16.);

/// Who the spinner's words reach.
enum SpinnerLabel {
    /// Drawn after the spokes and read by a screen reader.
    Shown(SharedString),
    /// Read by a screen reader and not drawn.
    Spoken(SharedString),
    /// No words: the spokes are neither named nor read.
    Unread,
}

/// The indeterminate spinner and the label that says what the app is doing.
#[derive(IntoElement)]
pub struct GpuiSpinner {
    label: SpinnerLabel,
    theme: GpuiTheme,
    motion: Option<MotionSettings>,
    side: Pixels,
}

impl GpuiSpinner {
    pub fn new(label: impl Into<SharedString>, theme: GpuiTheme) -> Self {
        Self::labelled(SpinnerLabel::Shown(label.into()), theme)
    }

    pub fn named_only(label: impl Into<SharedString>, theme: GpuiTheme) -> Self {
        Self::labelled(SpinnerLabel::Spoken(label.into()), theme)
    }

    pub fn unnamed(strings: &Strings, theme: GpuiTheme) -> Self {
        Self::named_only(text!(strings, Controls, "Loading"), theme)
    }

    /// The spokes alone, for a place whose own name already says what the app is waiting on, as a
    /// row that is one button does.
    pub fn unread(theme: GpuiTheme) -> Self {
        Self::labelled(SpinnerLabel::Unread, theme)
    }

    fn labelled(label: SpinnerLabel, theme: GpuiTheme) -> Self {
        Self { label, theme, motion: None, side: SIDE }
    }

    /// Draw the spokes in a square `side` wide.
    pub fn sized(mut self, side: Pixels) -> Self {
        self.side = side;
        self
    }

    pub fn in_motion_scope(mut self, motion: MotionSettings) -> Self {
        self.motion = Some(motion);
        self
    }
}

impl RenderOnce for GpuiSpinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = self.motion.unwrap_or_else(|| MotionSettings::for_window(window, cx));
        let interval = if cx.reduce_motion() { REDUCED_STEP } else { STEP };
        let ticking = window.is_visible() && !motion.is_fixed();
        let now = cx.background_executor().now();
        let state = window
            .use_keyed_state("spinner-cadence", cx, |_, _| Cadence { began: now, wake: None });
        let view = window.current_view();
        let mounted = state.downgrade();
        let step = state.update(cx, |cadence, cx| {
            if !ticking {
                cadence.wake = None;
                cadence.began = now;
                return 0;
            }
            let elapsed = now.saturating_duration_since(cadence.began).as_nanos();
            let steps = elapsed / interval.as_nanos();
            let remaining = interval.as_nanos() - elapsed % interval.as_nanos();
            let next = now + Duration::from_nanos(remaining as u64);
            if cadence.wake.as_ref().map(|(at, _)| *at) != Some(next) {
                let wake = window.spawn(cx, async move |cx| {
                    let delay = next.saturating_duration_since(cx.background_executor().now());
                    cx.background_executor().timer(delay).await;
                    let _result = cx.update(|window, cx| {
                        if window.is_visible() && mounted.upgrade().is_some() {
                            cx.notify(view);
                        }
                    });
                });
                cadence.wake = Some((next, wake));
            }
            (steps % SPOKES as u128) as usize
        });
        let color = self.theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let spokes = Spokes { step, color, side: self.side };
        let (name, shown) = match self.label {
            SpinnerLabel::Shown(name) => {
                let words = GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .min_w_0()
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(name.clone(), cx));
                (name, Some(words))
            }
            SpinnerLabel::Spoken(name) => (name, None),
            SpinnerLabel::Unread => return spokes.into_any_element(),
        };

        div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(progress_indicator("spinner-indicator", name, None, spokes, cx))
            .children(shown)
            .into_any_element()
    }
}

struct Cadence {
    began: Instant,
    wake: Option<(Instant, Task<()>)>,
}

#[derive(IntoElement)]
struct Spokes {
    step: usize,
    color: Rgba,
    side: Pixels,
}

impl RenderOnce for Spokes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let center = bounds.center();
                for spoke in 0..SPOKES {
                    let angle = spoke as f32 * TAU / SPOKES as f32;
                    let direction = point(angle.sin(), -angle.cos());
                    let scale = bounds.size.width / SIDE;
                    let mut path =
                        PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
                            line_width: 2. * scale,
                            line_cap: LineCap::Round,
                            ..Default::default()
                        }));
                    let at = |radius: f32| {
                        center + point(px(direction.x * radius), px(direction.y * radius)) * scale
                    };
                    path.move_to(at(4.));
                    path.line_to(at(7.));
                    let fade = (self.step + SPOKES - spoke) % SPOKES;
                    window.paint_path(
                        path.build().expect("two distinct points form a spoke"),
                        self.color.opacity(0.58 - fade as f32 * 0.073),
                    );
                }
            },
        )
        .size(self.side)
        .flex_shrink_0()
    }
}
