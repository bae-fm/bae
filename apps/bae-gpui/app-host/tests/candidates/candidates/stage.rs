//! A window that draws one of the import list's parts, the menus and popovers it opens, and what
//! its handlers were asked.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeFolderScanStatus, BridgeFolderScans, BridgeImportCounts,
    BridgeImportListOrder, BridgePendingFilter, BridgePendingFilterEntry, BridgeScanningFolder,
    BridgeWatchedFolder, BridgeWatchedFolderScanStatus,
};
use bae_gpui_bae_kit_views::{
    focus, view_work_counter::ViewWorkCounter, Presentations, WindowAction,
};
use bae_gpui_import_window::{
    CandidateListMenuActions, CandidateListMenuState, ImportListControls,
    ImportListControlsActions, ImportListControlsState,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement, Render,
    Styled, Window,
};

use crate::layer_window::{LayerParts, LayerWindow};

/// What the handlers were asked, in order.
pub(super) type Log = Rc<RefCell<Vec<String>>>;

type Act<Value> = Box<dyn Fn(Value, &mut Window, &mut gpui::App)>;

pub(super) struct Host<V> {
    root: FocusHandle,
    stack: Entity<Presentations>,
    view: Entity<V>,
}

impl<V: Render> Render for Host<V> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.view.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// A settled window over one part, which `V` draws.
pub(super) struct Stage<V: Render> {
    pub(super) layers: LayerWindow<Host<V>>,
    pub(super) view: Entity<V>,
    pub(super) log: Log,
}

impl<V: Render> Stage<V> {
    pub(super) async fn open(
        build: impl FnOnce(&LayerParts, Log, &mut Window, &mut gpui::App) -> Entity<V> + 'static,
    ) -> Self {
        let log = Log::default();
        let seen = log.clone();
        let layers = LayerWindow::open("en-US", move |parts, window, cx| {
            let view = build(&parts, seen, window, cx);
            Host { root: parts.root, stack: parts.stack, view }
        })
        .await;
        let host = layers.view.clone();
        let view = layers.component.app.cx.update(|cx| host.read(cx).view.clone());
        Self { layers, view, log }
    }

    pub(super) fn settle(&mut self) {
        self.layers.component.app.settle().unwrap();
    }

    /// Change the part as its caller would, within a discrete input's budget.
    pub(super) fn change(
        &mut self,
        label: &'static str,
        change: impl FnOnce(&mut V, &mut Window, &mut Context<V>),
    ) {
        let view = self.view.clone();
        self.layers
            .component
            .update(label, |_, window, cx| view.update(cx, |view, cx| change(view, window, cx)));
    }

    /// Press the control drawn as `id`, within `budget`.
    pub(super) fn press(&mut self, budget: WorkBudget, id: &'static str) {
        self.layers.component.counted(budget, |window| window.click(id));
    }

    /// Press the middle of the painted element named `label`, within `budget`.
    pub(super) fn press_named(&mut self, budget: WorkBudget, label: &str) {
        let at = self.center_of(label);
        self.layers
            .component
            .counted(budget, |window| window.visual.simulate_click(at, Modifiers::none()));
    }

    fn center_of(&mut self, label: &str) -> gpui::Point<gpui::Pixels> {
        let painted = self.layers.component.input.painted_elements();
        let mut named = painted.iter().filter(|(_, name, _)| name == label);
        let (.., bounds) =
            named.next().unwrap_or_else(|| panic!("nothing is painted as {label}: {painted:?}"));
        bounds.center()
    }

    pub(super) fn words(&mut self) -> Vec<String> {
        self.layers.component.input.painted_words()
    }

    pub(super) fn keys(&mut self, keys: &str) {
        self.layers.component.input.shortcut(keys);
        self.settle();
    }

    /// Press `keys`, within `budget`.
    pub(super) fn keys_within(&mut self, budget: WorkBudget, keys: &str) {
        self.layers.component.counted(budget, |window| window.shortcut(keys));
    }

    /// The accessibility node of `role` named `label`.
    pub(super) fn node(&mut self, role: &str, label: &str) -> serde_json::Value {
        if !self.layers.component.input.visual.update(|window, _| window.is_a11y_active()) {
            self.layers.component.input.activate_accessibility();
            self.settle();
        }
        self.layers.component.input.accessible_node(role, label)
    }

    /// What assistive technology calls the control that has the keys.
    pub(super) fn focused(&mut self) -> String {
        let tree = self.layers.component.input.tree();
        let key = tree["gpui_focus"].as_str().expect("a control has the keys");
        let label = tree["nodes"][key]["aria"]["label"].as_str();
        label.expect("the focused control has a name").to_owned()
    }

    pub(super) fn log(&self) -> Vec<String> {
        self.log.borrow().clone()
    }

    pub(super) fn close(self) {
        self.layers.close();
    }
}

pub(super) fn record<Value: std::fmt::Debug + 'static>(
    log: &Log,
    name: &'static str,
) -> Act<Value> {
    let log = log.clone();
    Box::new(move |value, _, _| log.borrow_mut().push(format!("{name} {value:?}")))
}

pub(super) fn press_of(log: &Log, name: &'static str) -> WindowAction {
    let log = log.clone();
    Rc::new(move |_, _| log.borrow_mut().push(name.to_owned()))
}

/// The entries of a Found tab of three rows, `in_progress` of them being worked on.
pub(super) fn entries(in_progress: u32) -> Vec<BridgePendingFilterEntry> {
    vec![
        entry(BridgePendingFilter::All, 3),
        entry(BridgePendingFilter::InProgress, in_progress),
        entry(BridgePendingFilter::NotLookedUp, 3 - in_progress),
    ]
}

/// An entry of `count` rows, which can be chosen while it has any.
pub(super) fn entry(filter: BridgePendingFilter, count: u32) -> BridgePendingFilterEntry {
    BridgePendingFilterEntry { filter, count, selectable: count > 0 }
}

pub(super) fn watched(name: &str, status: BridgeFolderScanStatus) -> BridgeWatchedFolderScanStatus {
    let path = format!("/{name}");
    BridgeWatchedFolderScanStatus {
        folder: BridgeWatchedFolder {
            path: path_bytes(std::path::Path::new(&path)),
            path_text: path,
            name: name.to_owned(),
        },
        status,
    }
}

pub(super) fn complete() -> BridgeFolderScanStatus {
    BridgeFolderScanStatus::Complete { on_network_volume: false }
}

/// The scans of `statuses`' watched folders, none of them running.
pub(super) fn folder_scans(statuses: Vec<BridgeWatchedFolderScanStatus>) -> BridgeFolderScans {
    let has_problem = statuses.iter().any(|folder| {
        matches!(
            folder.status,
            BridgeFolderScanStatus::Failed { .. } | BridgeFolderScanStatus::NotWatched { .. }
        )
    });
    BridgeFolderScans { statuses, has_problem, scanning: false, alerts: Vec::new() }
}

/// A menu over one watched folder, Imports, with nothing narrowing Found.
pub(super) fn menu_state(
    entries: Vec<BridgePendingFilterEntry>,
    status: BridgeFolderScanStatus,
) -> ImportListControlsState {
    let menu = CandidateListMenuState {
        refreshing_folders: Default::default(),
        has_groups: false,
        sort_order: BridgeImportListOrder::NewestFirst,
        pending_filter: BridgePendingFilter::All,
        pending_filter_entries: Some(entries),
        pending_filter_applies: true,
    };
    ImportListControlsState {
        folder_scans: Some(folder_scans(vec![watched("Imports", status)])),
        menu: Some(menu),
        ..Default::default()
    }
}

/// The menu's own state in `state`.
pub(super) fn menu(state: &mut ImportListControlsState) -> &mut CandidateListMenuState {
    state.menu.as_mut().expect("the state has a menu")
}

/// The watched folders in `state`.
pub(super) fn folders(
    state: &mut ImportListControlsState,
) -> &mut Vec<BridgeWatchedFolderScanStatus> {
    &mut state.folder_scans.as_mut().expect("core has sent the folders").statuses
}

pub(super) fn counts(identified: u32, admitted: u32, imports: u32) -> BridgeImportCounts {
    let identified_fraction =
        if admitted == 0 { 0. } else { f64::from(identified) / f64::from(admitted) };
    BridgeImportCounts { identified, admitted, identified_fraction, imports_in_flight: imports }
}

pub(super) fn scanning(name: &str, found: u64) -> BridgeScanningFolder {
    BridgeScanningFolder { folder: watched(name, complete()).folder, found }
}

/// Handlers that note what they were asked in `log`.
pub(super) fn actions(log: &Log) -> ImportListControlsActions {
    ImportListControlsActions {
        on_go_to_unidentified: press_of(log, "go to unidentified"),
        on_cancel_identification: press_of(log, "cancel identification"),
        on_cancel_imports: press_of(log, "cancel imports"),
        menu: Rc::new(CandidateListMenuActions {
            on_set_sort_order: record(log, "sort"),
            on_set_pending_filter: record(log, "filter"),
            on_add_folder: record(log, "add folder"),
            on_set_all_groups_expanded: record(log, "groups"),
            on_refresh_folder: {
                let log = log.clone();
                Box::new(move |folder: BridgeWatchedFolderScanStatus, _, _| {
                    log.borrow_mut().push(format!("refresh {}", folder.folder.name))
                })
            },
            on_reveal_folder: record(log, "reveal"),
            on_remove_folder: record(log, "remove"),
        }),
        report_bug: {
            let log = log.clone();
            Rc::new(move |bug| log.borrow_mut().push(format!("bug {bug}")))
        },
    }
}

/// A window over the buttons at the end of the filter row, showing `state`.
pub(super) async fn controls(state: ImportListControlsState) -> Stage<ImportListControls> {
    Stage::open(move |parts, log, _, cx| {
        let (theme, strings, stack) =
            (parts.theme.clone(), parts.strings.clone(), parts.stack.clone());
        cx.new(|cx| ImportListControls::new(state, actions(&log), theme, strings, stack, cx))
    })
    .await
}
