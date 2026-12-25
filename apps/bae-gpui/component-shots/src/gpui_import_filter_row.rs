use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeFolderScans, BridgeImportCounts, BridgeImportListOrder,
    BridgeNarrowedCount, BridgePendingFilter,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_import_window::{
    CandidateListMenuActions, CandidateListMenuState, GpuiImportFilterRow, ImportListControls,
    ImportListControlsActions, ImportListControlsState,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

/// What a row of the preview turns on.
#[derive(Clone, Copy, Default)]
pub(super) struct Row {
    pub(super) text: &'static str,
    pub(super) narrowed: Option<BridgeNarrowedCount>,
    pub(super) identifying: bool,
    pub(super) importing: bool,
    pub(super) scanning: bool,
    pub(super) filtered: bool,
    /// Whether a watched folder has a problem.
    pub(super) problem: bool,
}

const NARROWED: Option<BridgeNarrowedCount> = Some(BridgeNarrowedCount { shown: 2, total: 14 });

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.import-filter-row.resting", |w, cx| draw(Row::default(), w, cx)),
    component("gpui.component.import-filter-row.typed", |w, cx| {
        draw(Row { text: "tide", narrowed: NARROWED, filtered: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.identifying", |w, cx| {
        draw(Row { identifying: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.importing", |w, cx| {
        draw(Row { importing: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.scanning", |w, cx| {
        draw(Row { scanning: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.filtered", |w, cx| {
        draw(Row { filtered: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.folder-problem", |w, cx| {
        draw(Row { problem: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.import-filter-row.all-at-once", |w, cx| {
        let row = Row {
            text: "tide",
            narrowed: NARROWED,
            identifying: true,
            importing: true,
            scanning: true,
            filtered: true,
            problem: false,
        };
        draw(row, w, cx)
    }),
];

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    preview(div().w(px(420.)).child(filter_row(row, window, cx)))
}

/// The filter row with what `row` turns on.
pub(super) fn filter_row(
    row: Row,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiImportFilterRow> {
    let look = BaeShotLook::COMPONENT;
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let root = cx.focus_handle();
    let stack =
        cx.new(|cx| Presentations::new(root, theme.clone(), strings.clone(), true, window, cx));
    let state = ImportListControlsState {
        counts: Some(BridgeImportCounts {
            identified: 4,
            admitted: if row.identifying { 10 } else { 0 },
            identified_fraction: if row.identifying { 0.4 } else { 0. },
            imports_in_flight: u32::from(row.importing),
        }),
        folder_scans: Some(BridgeFolderScans {
            statuses: Vec::new(),
            has_problem: row.problem,
            scanning: row.scanning,
            alerts: Vec::new(),
        }),
        scanning_folders: Vec::new(),
        menu: Some(menu(row.filtered)),
    };
    let controls = cx.new(|cx| {
        ImportListControls::new(state, actions(), theme.clone(), strings.clone(), stack, cx)
    });
    cx.new(|cx| {
        GpuiImportFilterRow::new(
            row.text.to_owned(),
            row.narrowed,
            controls.into(),
            theme,
            strings,
            Rc::new(|_, _, _| {}),
            window,
            cx,
        )
    })
}

fn menu(filtered: bool) -> CandidateListMenuState {
    CandidateListMenuState {
        refreshing_folders: Default::default(),
        has_groups: false,
        sort_order: BridgeImportListOrder::NewestFirst,
        pending_filter: if filtered {
            BridgePendingFilter::NeedsYou
        } else {
            BridgePendingFilter::All
        },
        pending_filter_entries: Some(Vec::new()),
        pending_filter_applies: true,
    }
}

fn actions() -> ImportListControlsActions {
    ImportListControlsActions {
        on_go_to_unidentified: Rc::new(|_, _| {}),
        on_cancel_identification: Rc::new(|_, _| {}),
        on_cancel_imports: Rc::new(|_, _| {}),
        menu: Rc::new(CandidateListMenuActions {
            on_set_sort_order: Box::new(|_, _, _| {}),
            on_set_pending_filter: Box::new(|_, _, _| {}),
            on_add_folder: Box::new(|_, _, _| {}),
            on_set_all_groups_expanded: Box::new(|_, _, _| {}),
            on_refresh_folder: Box::new(|_, _, _| {}),
            on_reveal_folder: Box::new(|_, _, _| {}),
            on_remove_folder: Box::new(|_, _, _| {}),
        }),
        report_bug: Rc::new(|_| {}),
    }
}
