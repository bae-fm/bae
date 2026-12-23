use std::rc::Rc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeListedCastReceiver, BridgeRendererKind};
use bae_gpui_bae_kit_services::cast_start::Connecting;
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_now_playing::GpuiCastPopover;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_cast_row::listed,
    gpui_presentations::stack,
    scenes::{component, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.cast-popover.casting", |window, cx| {
        let receivers = [
            listed("Living Room", BridgeRendererKind::Cast, true),
            listed("Den receiver", BridgeRendererKind::Dlna, false),
            listed("Kitchen", BridgeRendererKind::AirPlay, false),
        ];
        popover(&receivers, None, window, cx)
    }),
    component("gpui.component.cast-popover.long-names", |window, cx| {
        let receivers = [
            listed("Upstairs Living Room Soundbar", BridgeRendererKind::Cast, true),
            listed("Home theater receiver in the basement", BridgeRendererKind::Dlna, false),
            listed("Kitchen", BridgeRendererKind::AirPlay, false),
        ];
        popover(&receivers, None, window, cx)
    }),
    component("gpui.component.cast-popover.not-casting", |window, cx| {
        popover(&found(), None, window, cx)
    }),
    component("gpui.component.cast-popover.connecting", |window, cx| waiting(false, window, cx)),
    component("gpui.component.cast-popover.owner-deciding", |window, cx| waiting(true, window, cx)),
    component("gpui.component.cast-popover.no-receivers", |window, cx| {
        popover(&[], None, window, cx)
    }),
];

fn found() -> [BridgeListedCastReceiver; 3] {
    [
        listed("Den receiver", BridgeRendererKind::Dlna, false),
        listed("Kitchen", BridgeRendererKind::AirPlay, false),
        listed("Living Room", BridgeRendererKind::Cast, false),
    ]
}

fn waiting(owner_deciding: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let receiver = listed("Kitchen", BridgeRendererKind::AirPlay, false).receiver;
    let connecting = Connecting { receiver, owner_deciding };
    popover(&found(), Some(&connecting), window, cx)
}

/// The popover of `receivers` above the place of its button, as the preview draws it.
fn popover(
    receivers: &[BridgeListedCastReceiver],
    connecting: Option<&Connecting>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let stack = stack(window, cx);
    let (theme, strings, details) = window
        .use_keyed_state("cast-popover-look", cx, |_, cx| {
            let theme = GpuiWindowTheme::fixed(look.theme(), cx);
            (theme, cx.new(|_| look.strings()), cx.focus_handle())
        })
        .read(cx)
        .clone();
    let content = GpuiCastPopover {
        receivers,
        lists_nothing: receivers.is_empty(),
        ended_failure: None,
        read_failure: None,
        connecting,
        on_cast: Rc::new(|_, _, _| {}),
        on_disconnect: Rc::new(|_, _| {}),
        stack,
        details: &details,
        theme,
        strings,
    }
    .element(window, cx)
    .into_any_element();
    let popover = GpuiPopover {
        theme: look.theme(),
        width: GpuiCastPopover::WIDTH,
        flush: true,
        arrow: PopoverArrow::FromRight { above_control: true, distance: px(130.) },
        content,
    };
    div()
        .relative()
        .w_full()
        .h(px(260.))
        .bg(look.theme().surfaces().elevated)
        .child(div().absolute().bottom(px(10.)).right_0().child(popover))
        .into_any_element()
}
