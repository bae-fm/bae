use std::rc::Rc;

use bae_gpui_bae_kit::BridgeRepeatMode;
use bae_gpui_now_playing::GpuiTransport;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Window};

use crate::scenes::{component, preview, ComponentDraw};

/// What the preview's row passes the transport.
#[derive(Default)]
struct Row {
    playing: bool,
    waiting: bool,
    shuffle: bool,
    repeat: bool,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.transport.paused", |window, cx| {
        transport(Row::default(), window, cx)
    }),
    component("gpui.component.transport.playing", |window, cx| {
        transport(Row { playing: true, ..Default::default() }, window, cx)
    }),
    component("gpui.component.transport.waiting", |window, cx| {
        transport(Row { playing: true, waiting: true, ..Default::default() }, window, cx)
    }),
    component("gpui.component.transport.shuffle", |window, cx| {
        transport(Row { shuffle: true, ..Default::default() }, window, cx)
    }),
    component("gpui.component.transport.repeat", |window, cx| {
        transport(Row { repeat: true, ..Default::default() }, window, cx)
    }),
];

fn transport(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = window
        .use_keyed_state("transport-strings", cx, |_, cx| cx.new(|_| look.strings()))
        .read(cx)
        .clone();
    preview(GpuiTransport {
        is_playing: row.playing,
        waits_on_storage: row.waiting,
        shuffled: row.shuffle,
        repeat_mode: Some(if row.repeat {
            BridgeRepeatMode::Context
        } else {
            BridgeRepeatMode::Off
        }),
        on_set_playing: Rc::new(|_, _, _| {}),
        on_next: Rc::new(|_, _| {}),
        on_previous: Rc::new(|_, _| {}),
        on_set_shuffle: Rc::new(|_, _, _| {}),
        on_set_repeat_mode: Rc::new(|_, _, _| {}),
        theme: look.theme(),
        strings,
    })
}
