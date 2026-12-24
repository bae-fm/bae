//! `GpuiImportGroupHeader`, one shot for each row of its preview.

use std::sync::Arc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeFolderReleaseDecisionKey, BridgeTriageGroup};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::{LatestStream, OutboxStore};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_import_window::{GpuiImportGroupHeader, ImportListRowEnvironment};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::{
    gpui_import_row::idle_actions,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.import-group-header.default", |window, cx| draw(true, window, cx)),
    component("gpui.component.import-group-header.folded", |window, cx| draw(false, window, cx)),
];

fn draw(expanded: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let environment = window.use_keyed_state("import-group-environment", cx, |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let root = cx.focus_handle();
        let menus =
            cx.new(|cx| Presentations::new(root, theme.clone(), strings.clone(), true, window, cx));
        let images = Arc::new(FakeImages::new(OwedAnswers::default()));
        ImportListRowEnvironment::new(
            theme,
            strings,
            ImageStore::new(images, cx.background_executor().clone()),
            LatestStream::default(),
            cx.new(|_| OutboxStore::new(false)),
            menus,
        )
    });
    let environment = environment.read(cx).clone();
    let name = "Archive/Unsorted recordings/Second transfer/Side sessions/Low Tide Hours";
    let group = BridgeTriageGroup {
        key: BridgeFolderReleaseDecisionKey {
            watched_folder_path: b"/watch".to_vec(),
            relative_folder: name.as_bytes().to_vec(),
        },
        name: name.into(),
        combinable: false,
    };
    let header = GpuiImportGroupHeader { id: "header".into(), group, expanded };
    let drawn = header.element(&environment, &idle_actions(), window, cx);
    preview(div().w(px(420.)).child(drawn))
}
