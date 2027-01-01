use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeStorageFilter, LibraryHome};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_manager::{GpuiStorageToolbar, StorageToolbarHandlers, StorageToolbarState};
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, IntoElement, Render, Styled, Tiling, Window,
};

use crate::{
    gpui_transfer_queue_rate::look,
    scenes::{component, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.storage-toolbar.default", |window, cx| {
        draw(active(BridgeStorageFilter::All, "", false), window, cx)
    }),
    component("gpui.component.storage-toolbar.inspector-on", |window, cx| {
        draw(active(BridgeStorageFilter::All, "", true), window, cx)
    }),
    component("gpui.component.storage-toolbar.filtered", |window, cx| {
        draw(active(BridgeStorageFilter::Remote, "harbor", false), window, cx)
    }),
    component("gpui.component.storage-toolbar.no-library", |window, cx| {
        draw(StorageToolbarState::Unavailable, window, cx)
    }),
];

fn active(filter: BridgeStorageFilter, search: &str, inspector: bool) -> StorageToolbarState {
    StorageToolbarState::Active {
        home: LibraryHome::Cloud,
        filter,
        search: search.into(),
        inspector,
    }
}

/// The window the board draws the toolbar in, with nothing under it.
struct ToolbarWindow {
    toolbar: Entity<GpuiStorageToolbar>,
    frame: GpuiWindow,
    look: bae_gpui_storage_manager::StorageBarLook,
}

impl Render for ToolbarWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let toolbar = self.toolbar.update(cx, |toolbar, cx| toolbar.toolbar(window, cx));
        self.frame.titled_frame(
            WindowFrame::Client {
                maximized: false,
                tiling: Tiling::default(),
                resizable: true,
                minimizable: true,
            },
            div().flex_1(),
            toolbar,
            self.look.theme.read(cx).theme(),
            self.look.strings.read(cx),
            cx,
        )
    }
}

fn draw(state: StorageToolbarState, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<Entity<ToolbarWindow>> =
        window.use_keyed_state("toolbar", cx, |window, cx| {
            let look = look(cx);
            let handlers = Rc::new(StorageToolbarHandlers {
                choose_filter: Box::new(|_, _, _| {}),
                search: Box::new(|_, _, _| {}),
                show_inspector: Box::new(|_, _, _| {}),
                unknown_segment: Box::new(|_, _, _| {}),
            });
            cx.new(|cx| ToolbarWindow {
                toolbar: cx
                    .new(|cx| GpuiStorageToolbar::new(state, handlers, look.clone(), window, cx)),
                frame: GpuiWindow::new(cx),
                look,
            })
        });
    shown.read(cx).clone().into_any_element()
}
