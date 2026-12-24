use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::modal_overlay;
use bae_gpui_components::{GpuiSheet, GpuiWindow, SheetHeading, SheetLayout, WindowFrame};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyWindowHandle, App, Decorations, Div, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Tiling,
};

use crate::{
    gpui_sheet_footer::footer,
    scenes::{component, preview_slot, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.sheet.default", |window, cx| {
        let sheet = cloud_home(cx);
        let theme = sheet.theme;
        preview_window(cx).child(modal_overlay(sheet, theme, true, window)).into_any_element()
    }),
    component("gpui.component.sheet.large", |window, cx| {
        let sheet = large_sheet(false, cx);
        let theme = sheet.theme;
        preview_window(cx).child(modal_overlay(sheet, theme, true, window)).into_any_element()
    }),
    component("gpui.component.sheet.nested", |window, cx| {
        let parent = large_sheet(true, cx);
        let theme = parent.theme;
        preview_window(cx)
            .child(modal_overlay(parent, theme, true, window))
            .child(modal_overlay(cloud_home(cx), theme, false, window))
            .into_any_element()
    }),
    component("gpui.component.sheet.without-scrim", |_, cx| {
        let sheet = cloud_home(cx);
        div()
            .size_full()
            .flex()
            .items_start()
            .bg(sheet.theme.surfaces().elevated)
            .pt(ThemeSpace::PAGE + ThemeSpace::INLINE)
            .child(sheet)
            .into_any_element()
    }),
];

fn cloud_home(cx: &App) -> GpuiSheet {
    GpuiSheet {
        width: px(460.),
        layout: SheetLayout::Content(Some(SheetHeading {
            title: "Set up a cloud home".into(),
            message: None,
        })),
        content: preview_slot("Content", cx),
        footer: Some(footer(&[], cx).into_any_element()),
        theme: BaeShotLook::COMPONENT.theme(),
        dimmed: false,
    }
}

fn large_sheet(dimmed: bool, cx: &App) -> GpuiSheet {
    GpuiSheet {
        width: px(460.),
        layout: SheetLayout::Fixed { height: px(200.), name: None },
        content: preview_slot("Content", cx),
        footer: Some(footer(&[], cx).into_any_element()),
        theme: BaeShotLook::COMPONENT.theme(),
        dimmed,
    }
}

pub(super) fn preview_window(cx: &App) -> Div {
    let look = BaeShotLook::COMPONENT;
    GpuiWindow::new(cx).frame(
        WindowFrame::Client {
            maximized: false,
            tiling: Tiling::default(),
            resizable: true,
            minimizable: true,
        },
        div(),
        look.theme(),
        &look.strings(),
        cx,
    )
}

/// Settle a shot over [`preview_window`], whose window draws its own frame, so that what covers
/// the whole window rounds its corners as the frame does.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.simulate_window_decorations_change(
        window,
        Decorations::Client { tiling: Tiling::default() },
    );
    super::storage_preview::settle_with_transfers(cx, window)
}
