use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeTriageTab, BridgeTriageTabCounts};
use bae_gpui_import_window::GpuiImportTabs;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled};
use BridgeTriageTab::{Done, Pending, Skipped};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.import-tabs.found-open", |_, cx| draw(Pending, 14, 31, 2, cx)),
    component("gpui.component.import-tabs.imported-open", |_, cx| draw(Done, 14, 31, 2, cx)),
    component("gpui.component.import-tabs.skipped-open", |_, cx| draw(Skipped, 14, 31, 2, cx)),
    component("gpui.component.import-tabs.nothing-found", |_, cx| draw(Pending, 0, 31, 0, cx)),
];

fn draw(tab: BridgeTriageTab, pending: u32, done: u32, skipped: u32, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = cx.new(|_| look.strings());
    let tabs = GpuiImportTabs {
        tab,
        counts: Some(BridgeTriageTabCounts { pending, done, skipped }),
        theme: look.theme(),
        strings,
        on_select: Rc::new(|_, _, _| {}),
    };
    preview(div().w(px(420.)).child(tabs.into_any_element()))
}
