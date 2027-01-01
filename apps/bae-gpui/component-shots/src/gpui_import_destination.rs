use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeImportDestination, LibraryHome};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.import-destination.this-mac", |window, cx| {
        destination(BridgeImportDestination::ThisDevice, true, window, cx)
    }),
    component("gpui.component.import-destination.cloud", |window, cx| {
        destination(BridgeImportDestination::Cloud, true, window, cx)
    }),
    component("gpui.component.import-destination.off", |window, cx| {
        destination(BridgeImportDestination::Cloud, false, window, cx)
    }),
];

fn destination(
    destination: BridgeImportDestination,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let stack = stack(window, cx);
    let strings = BaeShotLook::strings();
    let button = GpuiImportDestination {
        control: GpuiImportDestination::control("import-to", &cx.focus_handle(), &strings)
            .enabled(enabled),
        home: LibraryHome::Cloud,
        destination,
        stack,
        select: Rc::new(|_, _, _| {}),
    }
    .element(BaeShotLook::theme(), &strings);
    preview(div().flex().child(button)).into_any_element()
}
