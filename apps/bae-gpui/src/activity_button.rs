//! The title bar's Activity button.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_activity_mark,
    bridge_words::StatusTone,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeIcon, ThemeRadius, ThemeSize, ThemeSpace},
    BridgeActivityMark,
};
use bae_gpui_bae_kit_services::ActivityProblems;
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control, OnReturn},
    leaf,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, GpuiSpinner, PopoverPlacement, PopoverRequest, PresentationId, StatusGlyph,
    WindowAction,
};
use bae_gpui_storage_manager::QueuePauses;
use gpui::{
    div, px, size, AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Window,
};

use crate::activity::{activity_problems, ActivityParts, GpuiActivity};

/// The panel's width inside its popover, whose padding makes the face 360 wide.
const PANEL_WIDTH: Pixels = px(332.);
const SPINNER: Pixels = px(14.);

/// A spinner while bytes move or metadata downloads, a pause symbol while a queue is held and it
/// doesn't spin, or while metadata only waits and the panel is open, a warning symbol while a
/// problem the person hasn't dismissed is listed, and no button otherwise. A press opens the
/// Activity panel under it.
pub struct GpuiActivityButton {
    parts: ActivityParts,
    pauses: QueuePauses,
    problems: Entity<ActivityProblems>,
    focus: FocusHandle,
    anchor: AnchorBounds,
    /// The popover this button opened last.
    presented: Option<PresentationId>,
    /// Whether that popover is open.
    panel_open: bool,
}

/// What the button shows.
#[derive(Clone, Copy, PartialEq)]
struct Glyphs {
    spinner: bool,
    pause: bool,
    attention: bool,
}

impl Glyphs {
    /// How wide the button is with these.
    fn width(self) -> Pixels {
        let glyphs = [
            self.spinner.then_some(SPINNER),
            self.pause.then(|| GpuiThemeIcon::LARGE.symbol_size()),
            self.attention.then(|| GpuiThemeIcon::LARGE.circle_symbol_size()),
        ];
        glyphs
            .into_iter()
            .flatten()
            .reduce(|width, glyph| width + ThemeSpace::INLINE + glyph)
            .map_or(ThemeSize::HIT_TARGET, |width| width.max(ThemeSize::HIT_TARGET))
    }
}

impl GpuiActivityButton {
    /// How wide the button is at its widest, with the pause and the warning together. The
    /// spinner and the pause never show together, and the pause is wider than the spinner.
    pub(crate) fn widest() -> Pixels {
        Glyphs { spinner: false, pause: true, attention: true }.width()
    }

    /// `button` as a view of the width of what it shows and of the gap after it, which GPUI
    /// draws again only when the button changes. A button that shows nothing takes no room, and
    /// stays in the window's tree, so that its next change also draws the views around it.
    pub(crate) fn cached(button: &Entity<Self>, cx: &App) -> AnyElement {
        let (width, gap) = match button.read(cx).glyphs(cx) {
            Some(glyphs) => (glyphs.width(), ThemeSpace::GROUP),
            None => (px(0.), px(0.)),
        };
        let room = size(width, ThemeSize::HIT_TARGET);
        let direction = TextDirection::translated(button.read(cx).parts.look.strings.read(cx));
        direction
            .margin(div().flex_none(), px(0.), gap)
            .child(leaf(button.clone(), room))
            .into_any_element()
    }

    pub fn new(
        parts: ActivityParts,
        pauses: QueuePauses,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let problems = activity_problems(&parts, cx);
        cx.observe_in(parts.activity.indicator(), window, |button, _, window, cx| {
            button.changed(window, cx)
        })
        .detach();
        cx.observe_in(&problems, window, |button, _, window, cx| button.changed(window, cx))
            .detach();
        cx.observe(&parts.look.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.look.theme, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&parts.stack, window, |button, _, window, cx| {
            button.panel_changed(window, cx)
        })
        .detach();
        cx.on_release_in(window, Self::close).detach();
        Self {
            parts,
            pauses,
            problems,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            presented: None,
            panel_open: false,
        }
    }

    /// What the button shows, or `None` when there is no button.
    fn glyphs(&self, cx: &App) -> Option<Glyphs> {
        self.glyphs_with(self.panel_open, cx)
    }

    /// What the button shows with its panel open or not.
    fn glyphs_with(&self, panel_open: bool, cx: &App) -> Option<Glyphs> {
        let indicator = self.parts.activity.indicator().read(cx).as_ref();
        let mark =
            indicator.and_then(|indicator| bridge_activity_mark(indicator.clone(), panel_open));
        let glyphs = Glyphs {
            spinner: mark == Some(BridgeActivityMark::Spinner),
            pause: mark == Some(BridgeActivityMark::Pause),
            attention: self.problems.read(cx).needs_attention(),
        };
        (mark.is_some() || glyphs.attention).then_some(glyphs)
    }

    /// The panel opening or closing changes what the button shows while metadata only waits.
    fn panel_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let stack = self.parts.stack.read(cx);
        let open = self.presented.is_some_and(|presented| stack.is_open(presented));
        if open == self.panel_open {
            return;
        }
        let drawn = self.glyphs(cx);
        self.panel_open = open;
        if self.glyphs(cx) != drawn {
            self.changed(window, cx);
        }
    }

    /// A button that goes takes its panel with it.
    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.glyphs(cx).is_none() {
            self.close(window, cx);
        }
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(presented) = self.presented.take() {
            self.parts.stack.update(cx, |stack, cx| stack.withdraw(presented, window, cx));
        }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let button = cx.weak_entity();
        let close: WindowAction = Rc::new(move |window, cx| {
            // A released button has closed its panel.
            button.update_unless_released(cx, |button, cx| button.close(window, cx));
        });
        let panel = cx.new(|cx| {
            let (parts, pauses) = (self.parts.clone(), self.pauses.clone());
            GpuiActivity::new(parts, pauses, self.problems.clone(), close, cx)
        });
        let request = PopoverRequest {
            anchor: self.anchor.get(),
            placement: PopoverPlacement::Trailing,
            width: PANEL_WIDTH,
            flush: false,
            focus: panel.read(cx).focus(),
            content: panel.into(),
        };
        self.presented =
            self.parts.stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
    }

    fn content(&self, glyphs: Glyphs, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.parts.look.theme.read(cx).theme();
        let strings = self.parts.look.strings.read(cx);
        let title = text!(strings, Core, "core.activity.title").into_owned();
        let control = Control::new("activity-button", title, &self.focus);
        let warning = glyphs
            .attention
            .then(|| {
                StatusGlyph { tone: StatusTone::Warning, icon: GpuiThemeIcon::LARGE, muted: false }
                    .element(None, theme, cx)
            })
            .flatten();
        let view = div()
            .h(ThemeSize::HIT_TARGET)
            .min_w(ThemeSize::HIT_TARGET)
            .flex()
            .items_center()
            .justify_center()
            .gap(ThemeSpace::INLINE)
            .rounded(ThemeRadius::CONTROL)
            .children(glyphs.spinner.then(|| {
                div()
                    .debug_selector(|| "activity-button-spinner".into())
                    .child(GpuiSpinner::unread(theme).sized(SPINNER))
            }))
            .children(glyphs.pause.then(|| {
                let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
                let pause = symbol(
                    "pause.svg",
                    GpuiThemeIcon::LARGE.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_SECONDARY),
                )
                .group_hover("activity-button", move |style| style.text_color(primary));
                div().debug_selector(|| "activity-button-pause".into()).child(pause)
            }))
            .children(warning);
        let view = control
            .element(view, Role::Button, theme)
            .group("activity-button")
            .hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)))
            .active(|style| style.bg(theme.color(GpuiThemeColor::PRESSED)))
            .tooltip(help_tip(control.label.clone(), theme));
        let button = cx.weak_entity();
        control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| {
                // A removed button opens nothing.
                button.update_unless_released(cx, |button, cx| button.open(window, cx));
            },
            cx,
        )
    }
}

impl Render for GpuiActivityButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        match self.glyphs(cx) {
            Some(glyphs) => div()
                .relative()
                .flex()
                .child(self.content(glyphs, cx))
                .child(self.anchor.record())
                .into_any_element(),
            None => gpui::Empty.into_any_element(),
        }
    }
}
