//! The import list's column, with a slot where its table goes.

use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeNarrowedCount, BridgeTriageTab, BridgeTriageTabCounts};
use bae_gpui_import_window::{
    import_sidebar_column, GpuiImportTabs, ImportCandidateListSwitch, ImportListContent,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_import_filter_row::{filter_row, Row},
    scenes::{component, preview, preview_slot, ComponentDraw},
};

/// What a row of the preview shows.
#[derive(Clone, Copy)]
struct Column {
    tab: BridgeTriageTab,
    filter: Row,
    /// Whether the filter leaves no row to list.
    no_matches: bool,
    width: f32,
}

impl Column {
    fn found() -> Self {
        Self {
            tab: BridgeTriageTab::Pending,
            filter: Row::default(),
            no_matches: false,
            width: 420.,
        }
    }

    /// The column narrowed to `shown` of the 14 folders found by the words "tide".
    fn filtered(shown: u32) -> Self {
        let narrowed = Some(BridgeNarrowedCount { shown, total: 14 });
        let filter = Row { text: "tide", narrowed, filtered: true, ..Row::default() };
        Self { filter, no_matches: shown == 0, ..Self::found() }
    }
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.import-sidebar.found", |w, cx| draw(Column::found(), w, cx)),
    component("gpui.component.import-sidebar.imported-open", |w, cx| {
        draw(Column { tab: BridgeTriageTab::Done, ..Column::found() }, w, cx)
    }),
    component("gpui.component.import-sidebar.skipped-open", |w, cx| {
        draw(Column { tab: BridgeTriageTab::Skipped, ..Column::found() }, w, cx)
    }),
    component("gpui.component.import-sidebar.filtered", |w, cx| draw(Column::filtered(1), w, cx)),
    component("gpui.component.import-sidebar.busy", |w, cx| {
        let filter = Row { identifying: true, importing: true, scanning: true, ..Row::default() };
        draw(Column { filter, ..Column::found() }, w, cx)
    }),
    component("gpui.component.import-sidebar.empty", |w, cx| draw(Column::filtered(0), w, cx)),
    component("gpui.component.import-sidebar.narrow", |w, cx| {
        draw(Column { width: 410., ..Column::found() }, w, cx)
    }),
];

fn draw(column: Column, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = cx.new(|_| look.strings());
    let tabs = GpuiImportTabs {
        tab: column.tab,
        counts: Some(BridgeTriageTabCounts { pending: 14, done: 31, skipped: 2 }),
        theme: look.theme(),
        strings: strings.clone(),
        on_select: Rc::new(|_, _, _| {}),
    };
    let content = if column.no_matches {
        let content = ImportListContent::NoMatches;
        ImportCandidateListSwitch { content, theme: look.theme(), strings }.into_any_element()
    } else {
        div()
            .p(bae_gpui_bae_kit::theme::ThemeSpace::GROUP)
            .child(preview_slot("Candidate list", cx))
            .into_any_element()
    };
    let filter = filter_row(column.filter, window, cx);
    let column_view = import_sidebar_column(tabs, filter, content, window);
    preview(div().w(px(column.width)).h(px(360.)).child(column_view))
}
