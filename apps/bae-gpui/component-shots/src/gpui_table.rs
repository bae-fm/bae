use std::{path::Path, rc::Rc};

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, BridgeReleaseStorageAction, BridgeSortDirection, BridgeStorageFilter,
    BridgeStorageSort, BridgeStorageSortField,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, StorageListRequest};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fixtures::storage::StorageBoard;
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_cells::{StorageCellParts, StorageTableLayoutFile};
use bae_gpui_storage_manager::{
    GpuiTable, RowActions, StorageActionTargets, TableHandlers, TableParts,
};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, HeadlessAppContext, ParentElement,
    Pixels, Styled, Window,
};

use crate::{
    scenes::{component, preview, ComponentDraw},
    storage_preview::{library_settling, preview_library, settle_library},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.table.rows", |w, cx| {
        draw(StorageBoard::preview, None, px(120.), w, cx)
    }),
    component("gpui.component.table.selected", |w, cx| {
        draw(StorageBoard::preview, None, px(120.), w, cx)
    }),
    component("gpui.component.table.beside-the-inspector", |w, cx| {
        draw(StorageBoard::preview, Some(px(560.)), px(120.), w, cx)
    }),
    component("gpui.component.table.loading", |w, cx| {
        draw(StorageBoard::preview_loading, None, px(180.), w, cx)
    }),
];

/// Settle the table of `scene`, after the press that selects a row in the selected one.
pub(super) fn settle(
    scene: &str,
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    let settling = library_settling(cx);
    settle_library(&settling, cx, window)?;
    if scene == "gpui.component.table.selected" {
        let press = WindowStep::Press("Field Recordings");
        cx.update_window(window, |_, window, cx| press.perform(window, cx))?;
        settle_library(&settling, cx, window)?;
    }
    Ok(())
}

/// The menu's actions, which no preview runs.
struct NoActions;

impl RowActions for NoActions {
    fn run(
        &self,
        _: BridgeReleaseStorageAction,
        _: StorageActionTargets,
        _: &mut Window,
        _: &mut App,
    ) {
    }
    fn export(&self, _: StorageActionTargets, _: &mut Window, _: &mut App) {}
    fn save_as(&self, _: StorageActionTargets, _: &mut Window, _: &mut App) {}
    fn cancel_transitions(&self, _: Vec<String>, _: &Window, _: &mut App) {}
}

/// The table of `board`'s releases, `width` wide where the inspector takes the rest of the
/// preview's width, and `height` high.
fn draw(
    board: fn() -> StorageBoard,
    width: Option<Pixels>,
    height: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let library = preview_library(board, window, cx);
    let shown = window.use_keyed_state("storage-table", cx, |window, cx| {
        let chips = library.chips.clone();
        let request = StorageListRequest {
            filter: BridgeStorageFilter::All,
            sort: BridgeStorageSort {
                field: BridgeStorageSortField::AlbumTitle,
                direction: BridgeSortDirection::Ascending,
            },
            search: String::new(),
        };
        library.manager().update(cx, |manager, cx| manager.update(request.clone(), cx));
        let time_zone = DeviceTimeZone::default();
        time_zone.set(Some(DesktopTimeZone::UTC));
        let time_zone = cx.new(|_| time_zone);
        let images = library.images();
        let parts = TableParts {
            home: chips.home.clone(),
            strings: chips.strings.clone(),
            theme: chips.theme.clone(),
            stack: {
                let focus = cx.focus_handle();
                let (theme, strings) = (chips.theme.clone(), chips.strings.clone());
                cx.new(|cx| Presentations::new(focus, theme, strings, true, window, cx))
            },
            actions: Rc::new(NoActions),
            layout_file: StorageTableLayoutFile::new(Path::new("no-saved-columns")),
        };
        let cells = StorageCellParts::new(images, chips, time_zone);
        let handlers = TableHandlers {
            sort: Box::new(|_, _, _| {}),
            double_click: Box::new(|_, _, _| {}),
            inspect: Box::new(|_, _, _| {}),
            layout_failed: Box::new(|error, _, _| panic!("{error}")),
        };
        let manager = library.manager();
        cx.new(|cx| GpuiTable::new(manager, cells, parts, handlers, request.sort, window, cx))
    });
    let table = shown.read(cx).clone();
    let beside = div().h(height).flex().flex_col().child(table);
    preview(match width {
        Some(width) => beside.w(width),
        None => beside.w_full(),
    })
}
