use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCastReceiver, BridgeListedCastReceiver, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::cast_start::Connecting;
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_now_playing::{CastRowPlace, GpuiCastRows};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.cast-row.receivers", |window, cx| {
        let receivers = [
            listed("Living Room", BridgeRendererKind::Cast, true),
            listed("Den receiver", BridgeRendererKind::Dlna, false),
            listed("Kitchen", BridgeRendererKind::AirPlay, false),
        ];
        picker(&receivers, None, window, cx)
    }),
    component("gpui.component.cast-row.connecting", |window, cx| waiting(false, window, cx)),
    component("gpui.component.cast-row.owner-deciding", |window, cx| waiting(true, window, cx)),
    component("gpui.component.cast-row.menu", |window, cx| {
        let stack = stack(window, cx);
        let receivers = [listed("Kitchen", BridgeRendererKind::AirPlay, false)];
        boxed(CastRowPlace::Page { stack }, &receivers, None, BoxRow::Content, window, cx)
    }),
    component("gpui.component.cast-row.long-name", |window, cx| {
        let name = "Kitchen and dining room wireless speaker system";
        picker(&[listed(name, BridgeRendererKind::AirPlay, false)], None, window, cx)
    }),
];

pub(crate) fn listed(
    name: &str,
    kind: BridgeRendererKind,
    is_casting: bool,
) -> BridgeListedCastReceiver {
    BridgeListedCastReceiver {
        receiver: BridgeCastReceiver {
            id: name.into(),
            name: name.into(),
            kind,
            model: None,
            address: "192.0.2.1".into(),
            takes_volume: true,
        },
        is_casting,
    }
}

fn waiting(owner_deciding: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let receiver = listed("Kitchen", BridgeRendererKind::AirPlay, false);
    let connecting = Connecting { receiver: receiver.receiver.clone(), owner_deciding };
    picker(&[receiver], Some(&connecting), window, cx)
}

fn picker(
    receivers: &[BridgeListedCastReceiver],
    connecting: Option<&Connecting>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    boxed(CastRowPlace::Picker, receivers, connecting, BoxRow::Control, window, cx)
}

/// The rows of `receivers` in a box, each as the box row `row` makes of it.
fn boxed(
    place: CastRowPlace,
    receivers: &[BridgeListedCastReceiver],
    connecting: Option<&Connecting>,
    row: fn(AnyElement) -> BoxRow,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (theme, strings) = window
        .use_keyed_state("cast-row-look", cx, |_, cx| {
            let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
            (theme, cx.new(|_| BaeShotLook::strings()))
        })
        .read(cx)
        .clone();
    let rows = GpuiCastRows {
        place,
        receivers,
        connecting,
        on_cast: Rc::new(|_, _, _| {}),
        on_disconnect: Rc::new(|_, _| {}),
        theme,
        strings,
    }
    .elements();
    let rows = rows.into_iter().map(row).collect();
    preview(GpuiBox { rows, empty: None }.element(
        BaeShotLook::theme(),
        &BaeShotLook::strings(),
        window,
        cx,
    ))
}
