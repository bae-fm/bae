//! The count of the tracks just added to the queue, over the Queue button: the Mac's
//! `QueueAddBadge`.

use std::time::Duration;

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_services::{PlaybackStore, QueueItemsAdded};
use bae_gpui_bae_kit_views::{
    control::symbol, shot_elements::shot_text, view_work_counter::ViewWorkCounter, MotionSettings,
};
use gpui::{
    div, ease_out_quint, px, Animation, AnimationExt, Context, ElementId, Entity,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Task, Window,
};

/// How long the badge stands after an addition, before it goes.
const SHOWN: Duration = Duration::from_millis(1400);
const POP: Duration = Duration::from_millis(200);
const LEAVE: Duration = Duration::from_millis(200);
/// How far below its place the badge starts to pop up, and ends as it goes.
const RISE: Pixels = px(4.);

/// The badge of the latest addition: it pops up with the number of tracks core took, starts again
/// on a new number, and goes 1.4 s after the last one.
pub struct GpuiQueueAddBadge {
    shown: Option<Shown>,
    /// How many additions the badge has shown, which names each one's motion.
    additions: u64,
    /// Ends the shown badge; a new addition replaces it.
    ending: Option<Task<()>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

#[derive(Clone, Copy)]
struct Shown {
    count: u32,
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
            if badge.update(cx, |badge, cx| badge.leave(cx)).is_err() {
                return;
            }
            cx.background_executor().timer(LEAVE).await;
            drop(badge.update(cx, |badge, cx| {
                badge.shown = None;
                cx.notify();
            }));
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
        let theme = self.theme.read(cx).theme();
        let number: SharedString = self.strings.read(cx).integer(count.into()).into();
        let ink = theme.color(GpuiThemeColor::ON_FILL);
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
            .bg(theme.accent())
            .text_color(ink)
            .child(symbol("add.svg", GpuiThemeIcon::BADGE.symbol_size(), ink))
            .child(shot_text(number.clone(), cx));
        // A badge on its way out says nothing to a screen reader.
        let capsule = if leaving { capsule } else { capsule.role(Role::Label).aria_label(number) };
        if MotionSettings::for_window(window, cx).is_fixed() {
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
        div()
            .relative()
            .child(capsule)
            .with_animation(motion, animation, move |badge, delta| {
                let shown = if leaving { 1. - delta } else { delta };
                badge.opacity(shown).top(RISE * (1. - shown))
            })
            .into_any_element()
    }
}
