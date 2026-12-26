use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_release_editing::GpuiImportTable;
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::{
    gpui_import_track_row::table_setup,
    scenes::{component, preview, preview_slot, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.import-table.default", draw)];

/// The table's headings, with the preview's stand-in where its tracks' rows show.
fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let table = window.use_keyed_state("import-table", cx, |window, cx| {
        let setup = table_setup(window, cx);
        GpuiImportTable::new(setup, Vec::new(), window, cx)
    });
    let rows = preview_slot("Track rows", cx);
    preview(div().w_full().px(ThemeSpace::EDGE).flex().flex_col().child(table.clone()).child(rows))
}
