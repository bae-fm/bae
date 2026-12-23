use std::rc::Rc;

use bae_gpui_bae_kit::BridgeConfig;
use bae_gpui_fake_core::fake_config;
use bae_gpui_import_window::GpuiImportEmptyState;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.import-empty-state.no-discogs-key", |_, cx| draw(false, cx)),
    component("gpui.component.import-empty-state.discogs-key-added", |_, cx| draw(true, cx)),
];

fn draw(discogs_usable: bool, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = cx.new(|_| look.strings());
    let config = cx.new(|_| BridgeConfig { discogs_usable, ..fake_config("library-1") });
    preview(div().w_full().h(px(380.)).child(GpuiImportEmptyState {
        config,
        theme: look.theme(),
        strings,
        on_import_folder: Rc::new(|_, _| {}),
        on_add_discogs_key: Rc::new(|_, _| {}),
    }))
}
