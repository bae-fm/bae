//! The count of the tracks just added to the queue, over the Queue button: the Mac's
//! `QueueAddBadge`.

use std::{panic::Location, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_services::{PlaybackStore, QueueItemsAdded};
use bae_gpui_bae_kit_views::{
    control::symbol,
    shot_elements::{shot_text, unspoken},
    view_work_counter::ViewWorkCounter,
    MotionSettings,
};
use gpui::{
    div, ease_out_quint, point, px, A11ySubtreeBuilder, Animation, AnimationExt, App, Bounds,
    Context, Div, Element, ElementId, Entity, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Render, Role, SharedString,
    Stateful, StatefulInteractiveElement, Styled, Task, Window,
};

/// How long the badge stands after an addition, before it goes.
const SHOWN: Duration = Duration::from_millis(1400);
const POP: Duration = Duration::from_millis(200);
const LEAVE: Duration = Duration::from_millis(200);
/// How far below its place the badge starts to pop up, and ends as it goes.
const RISE: Pixels = px(4.);

/// The badge of the latest addition: it pops up with the number of tracks core took, starts again
/// on a new number, and fades 1.4 s after the last one, after which it paints nothing.
pub struct GpuiQueueAddBadge {
    shown: Option<Shown>,
    /// How many additions the badge has shown, which names each one's motion.
    additions: u64,
    /// Starts the shown badge's exit; a new addition replaces it.
    ending: Option<Task<()>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

#[derive(Clone, Copy)]
struct Shown {
    count: u32,
    /// Its time is up: it fades out, and stays unseen until the next addition.
    leaving: bool,
}

impl GpuiQueueAddBadge {
    pub fn new(
        store: &Entity<PlaybackStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(store, |badge, _, added: &QueueItemsAdded, cx| badge.show(added.0.get(), cx))
            .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        Self { shown: None, additions: 0, ending: None, theme, strings }
    }

    fn show(&mut self, count: u32, cx: &mut Context<Self>) {
        self.additions += 1;
        self.shown = Some(Shown { count, leaving: false });
        self.ending = Some(cx.spawn(async move |badge, cx| {
            cx.background_executor().timer(SHOWN).await;
            // A released bar has no badge to end.
            drop(badge.update(cx, |badge, cx| badge.leave(cx)));
        }));
        cx.notify();
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        if let Some(shown) = &mut self.shown {
            shown.leaving = true;
            cx.notify();
        }
    }
}

impl Render for GpuiQueueAddBadge {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(Shown { count, leaving }) = self.shown else {
            return div().into_any_element();
        };
        let motion_off = MotionSettings::for_window(window, cx).is_fixed();
        if leaving && motion_off {
            return div().into_any_element();
        }
        let theme = self.theme.read(cx).theme();
        let number: SharedString = self.strings.read(cx).integer(count.into()).into();
        let accent = theme.accent_colors();
        let ink = accent.on_fill;
        // A badge on its way out says nothing to a screen reader.
        let words = shot_text(number.clone(), cx);
        let words = if leaving { unspoken(words) } else { words };
        let capsule = GpuiThemeTextStyle::CHIP
            .styled_div(true)
            .id("queue-add-badge")
            .flex()
            .items_center()
            .gap(ThemeSpace::HAIRLINE)
            .whitespace_nowrap()
            .px(ThemeSpace::COMPACT)
            .py(ThemeSpace::LINE)
            .rounded(px(999.))
            .bg(accent.fill)
            .text_color(ink)
            .child(symbol("add.svg", GpuiThemeIcon::BADGE.symbol_size(), ink))
            .child(words);
        let capsule = if leaving { capsule } else { capsule.role(Role::Label).aria_label(number) };
        if motion_off {
            return capsule.into_any_element();
        }
        // Each addition pops up again, and goes once.
        let motion = ElementId::NamedInteger(
            if leaving { "queue-add-badge-leave" } else { "queue-add-badge-pop" }.into(),
            self.additions,
        );
        let animation = if leaving {
            Animation::new(LEAVE).with_easing(|delta| delta * delta)
        } else {
            Animation::new(POP).with_easing(ease_out_quint())
        };
        Lowered { capsule, drop: Pixels::ZERO, unseen: false }
            .with_animation(motion, animation, move |badge, delta| {
                let shown = if leaving { 1. - delta } else { delta };
                Lowered {
                    capsule: badge.capsule.opacity(shown),
                    drop: RISE * (1. - shown),
                    unseen: leaving && delta >= 1.,
                }
            })
            .into_any_element()
    }
}

/// The capsule painted `drop` below the place it is laid out at, so that its motion moves what
/// it paints and lays out nothing.
struct Lowered {
    capsule: Stateful<Div>,
    drop: Pixels,
    /// Its exit has ended, and it paints nothing.
    unseen: bool,
}

impl Element for Lowered {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.capsule)
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.capsule.source_location()
    }

    fn a11y_role(&self) -> Option<Role> {
        self.capsule.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut gpui::accesskit::Node) {
        self.capsule.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        // `StatefulInteractiveElement` has a builder of the same name.
        Element::a11y_synthetic_children(&mut self.capsule, prepaint, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.capsule.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let drop = point(Pixels::ZERO, self.drop);
        let capsule = &mut self.capsule;
        window.with_element_offset(drop, |window| {
            capsule.prepaint(id, inspector, bounds + drop, layout, window, cx)
        })
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.unseen {
            let bounds = bounds + point(Pixels::ZERO, self.drop);
            self.capsule.paint(id, inspector, bounds, layout, prepaint, window, cx);
        }
    }
}
