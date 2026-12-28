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
    div, px, radians, svg, AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce,
    SharedString, Styled, Svg, Task, TimedTransformation, Transformation, Window,
};

use crate::{progress_indicator, shot_elements::shown_text, MotionSettings};

const SPOKES: u128 = 8;
/// One turn.
const TURN: Duration = Duration::from_millis(800);
/// How long each step of a turn stays in place with reduced motion.
const REDUCED_STEP: Duration = Duration::from_millis(300);
const SIDE: Pixels = px(16.);
/// Eight spokes, the top one the brightest and each one anticlockwise from it fainter, so that
/// an eighth of a turn moves the brightness on by one spoke.
const SPOKES_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16" stroke="black" stroke-width="2" stroke-linecap="round"><path d="M8 4V1" stroke-opacity="0.58"/><path d="M8 4V1" transform="rotate(45 8 8)" stroke-opacity="0.069"/><path d="M8 4V1" transform="rotate(90 8 8)" stroke-opacity="0.142"/><path d="M8 4V1" transform="rotate(135 8 8)" stroke-opacity="0.215"/><path d="M8 4V1" transform="rotate(180 8 8)" stroke-opacity="0.288"/><path d="M8 4V1" transform="rotate(225 8 8)" stroke-opacity="0.361"/><path d="M8 4V1" transform="rotate(270 8 8)" stroke-opacity="0.434"/><path d="M8 4V1" transform="rotate(315 8 8)" stroke-opacity="0.507"/></svg>"#;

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
        Self { label, theme, side: SIDE }
    }

    /// Draw the spokes in a square `side` wide.
    pub fn sized(mut self, side: Pixels) -> Self {
        self.side = side;
        self
    }
}

impl RenderOnce for GpuiSpinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let spokes = svg()
            .data(SPOKES_SVG)
            .size(self.side)
            .flex_shrink_0()
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY));
        let spokes = turning(spokes, window, cx);
        match self.label {
            SpinnerLabel::Shown(name) => {
                named_wait("spinner-indicator", name, spokes, self.theme, cx)
            }
            SpinnerLabel::Spoken(name) => div()
                .flex()
                .items_center()
                .child(progress_indicator("spinner-indicator", name, None, spokes, cx))
                .into_any_element(),
            SpinnerLabel::Unread => spokes.into_any_element(),
        }
    }
}

/// A wait's `mark`, a spinner or a ring, with the words beside it that say what the app is
/// doing, which a screen reader calls the mark too.
pub fn named_wait(
    id: &'static str,
    words: SharedString,
    mark: impl IntoElement,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let shown = GpuiThemeTextStyle::DETAIL
        .styled_div(true)
        .min_w_0()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(shown_text(words.clone(), cx));
    div()
        .flex()
        .items_center()
        .gap(ThemeSpace::RELATED)
        .child(progress_indicator(id, words, None, mark, cx))
        .child(shown)
        .into_any_element()
}

/// `drawing` turning as a spinner does: steadily, once in 800 ms, in eight steps over 2.4 s
/// with reduced motion, and at rest in a shot.
pub fn turning(drawing: Svg, window: &mut Window, cx: &mut App) -> Svg {
    if MotionSettings::fixed_in(window, cx) {
        drawing
    } else if cx.reduce_motion() {
        // GPUI holds its timed transformations still with reduced motion, so the drawing
        // steps itself.
        let eighths = reduced_step(window, cx) as f32;
        drawing.with_transformation(Transformation::rotate(radians(eighths * TAU / SPOKES as f32)))
    } else {
        drawing.with_timed_transformation(TimedTransformation::rotation(
            TURN,
            Transformation::default(),
        ))
    }
}

struct Cadence {
    began: Instant,
    wake: Option<(Instant, Task<()>)>,
}

/// How many eighths of a turn a drawing with reduced motion has turned by now. Wakes the view
/// that contains the drawing when the next step is due.
fn reduced_step(window: &mut Window, cx: &mut App) -> u128 {
    let now = cx.background_executor().now();
    let state =
        window.use_keyed_state("spinner-cadence", cx, |_, _| Cadence { began: now, wake: None });
    let view = window.current_view();
    let mounted = state.downgrade();
    state.update(cx, |cadence, cx| {
        let elapsed = now.saturating_duration_since(cadence.began).as_nanos();
        let steps = elapsed / REDUCED_STEP.as_nanos();
        let remaining = REDUCED_STEP.as_nanos() - elapsed % REDUCED_STEP.as_nanos();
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
        steps % SPOKES
    })
}
