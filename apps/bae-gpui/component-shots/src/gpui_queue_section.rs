use std::rc::Rc;

use bae_gpui_bae_kit::BridgeQueueLane;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiInlineMenu;
use bae_gpui_playback_panes::{GpuiQueueSection, QueueClear, QueueSectionKind, QueueShuffle};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

const TITLE: &str = "Playing from · Low Tide Hours";

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.queue-section.playing-from", |_, cx| lane(true, Some(false), cx)),
    component("gpui.component.queue-section.playing-from-shuffled", |_, cx| {
        lane(true, Some(true), cx)
    }),
    component("gpui.component.queue-section.without-clear", |_, cx| lane(false, Some(false), cx)),
    component("gpui.component.queue-section.without-shuffle", |_, cx| lane(true, None, cx)),
    component("gpui.component.queue-section.day", |_, cx| {
        section(QueueSectionKind::Day { menu: None }, cx)
    }),
    component("gpui.component.queue-section.day-with-menu", day_with_menu),
];

fn lane(clear: bool, shuffled: Option<bool>, cx: &mut App) -> AnyElement {
    let (clear_focus, shuffle_focus) = (cx.focus_handle(), cx.focus_handle());
    let kind = QueueSectionKind::Lane {
        clear: clear.then(|| QueueClear {
            lane: BridgeQueueLane::Context,
            focus: &clear_focus,
            clear: Rc::new(|_, _| ()),
        }),
        shuffle: shuffled.map(|on| QueueShuffle {
            on,
            focus: &shuffle_focus,
            set: Rc::new(|_, _, _| ()),
        }),
    };
    section(kind, cx)
}

fn day_with_menu(window: &mut Window, cx: &mut App) -> AnyElement {
    let menu = GpuiInlineMenu {
        control: Control::new("whose", "Everyone", &cx.focus_handle()),
        action: false,
        entries: Rc::new(|_| Vec::new()),
        stack: stack(window, cx),
        theme: BaeShotLook::COMPONENT.theme(),
    };
    section(QueueSectionKind::Day { menu: Some(menu) }, cx)
}

fn section(kind: QueueSectionKind<'_>, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let section = GpuiQueueSection { title: TITLE.into(), kind, theme: look.theme() };
    preview(div().w_full().child(section.element(&look.strings(), cx))).into_any_element()
}
