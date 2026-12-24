//! A window that draws the import list's table over a fake list that the test changes.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_host::{import_fixtures::request, stage, test_strings::english, FakeApp};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeError, BridgeFolderReleaseDecisionKey, BridgeImportGroupHeader,
    BridgeImportGroupMember, BridgeImportListCount, BridgeImportListItem, BridgeImportQueueSummary,
    BridgeSelectionSummary, BridgeTriageGroup, BridgeTriageRow, BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::{ImageStore, ImportKeys};
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::WindowWork;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakeImportList, FakeImportListFixtures, FakeImportListPage,
};
use bae_gpui_import_window::{
    ImportCandidateTable, ImportCandidateTableLayout, ImportListEntryActions,
    ImportListRowEnvironment,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    import_list_slot::{ImportListPlace, ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AppContext, Entity, IntoElement, Modifiers, ParentElement, Pixels, Point,
    ScrollDelta, ScrollEvent, Styled, WindowId,
};

use super::import_rows::{actions, folder_row, names, Asked};

pub(super) const WIDTH: f32 = 420.;
pub(super) const HEIGHT: f32 = 600.;

/// A release's row of the folder `Release {index}`, which names no release.
pub(super) fn release_row(index: usize) -> BridgeTriageRow {
    BridgeTriageRow {
        folder_name: format!("Release {index}"),
        ..folder_row(&format!("/library/release {index}"))
    }
}

pub(super) fn release(index: usize) -> BridgeImportListItem {
    member(index, None)
}

pub(super) fn member(index: usize, group: Option<BridgeImportGroupMember>) -> BridgeImportListItem {
    BridgeImportListItem::Candidate {
        stable_key: format!("row-{index}"),
        row: release_row(index),
        group,
    }
}

/// The header of the group `Group {index}`, open.
pub(super) fn group_header(index: usize) -> BridgeImportGroupHeader {
    let folder = format!("Group {index}").into_bytes();
    BridgeImportGroupHeader {
        stable_key: format!("header-{index}"),
        group: BridgeTriageGroup {
            name: format!("Group {index}"),
            key: BridgeFolderReleaseDecisionKey {
                watched_folder_path: b"/library".to_vec(),
                relative_folder: folder,
            },
            combinable: true,
        },
        watched_folder_path: b"/library".to_vec(),
        expanded: true,
        entry_count: 19,
        shows_no_member: false,
    }
}

pub(super) fn header(index: usize) -> BridgeImportListItem {
    BridgeImportListItem::GroupHeader { header: group_header(index) }
}

pub(super) fn releases(count: usize) -> Vec<BridgeImportListItem> {
    (0..count).map(release).collect()
}

/// A header at each of `headers`, the releases under it up to the next one.
pub(super) fn grouped(count: usize, headers: &[usize]) -> Vec<BridgeImportListItem> {
    (0..count)
        .map(|index| {
            if headers.contains(&index) {
                return header(index);
            }
            let above = headers.iter().rev().find(|&&at| at < index).expect("a header leads");
            let last = headers.contains(&(index + 1)) || index + 1 == count;
            member(index, Some(BridgeImportGroupMember { header: group_header(*above), last }))
        })
        .collect()
}

pub(super) fn page(rows: Vec<BridgeImportListItem>) -> FakeImportListPage {
    let count = rows.len() as u32;
    FakeImportListPage {
        count: BridgeImportListCount {
            rows: u64::from(count),
            narrowed: None,
            tabs: BridgeTriageTabCounts { pending: count, done: 0, skipped: 0 },
        },
        rows,
    }
}

pub(super) fn fixtures(rows: Vec<BridgeImportListItem>) -> FakeImportListFixtures {
    let mut fixtures = FakeImportListFixtures {
        summary: Some(BridgeImportQueueSummary { has_watched_folders: true, has_groups: true }),
        filters: Some(Vec::new()),
        ..Default::default()
    };
    fixtures.pages.set(request(), vec![Ok(page(rows))]);
    fixtures.selection.set(
        Vec::new(),
        vec![Ok(BridgeSelectionSummary { count: 0, single: None, offers: Vec::new() })],
    );
    fixtures
}

type Table = Entity<ImportCandidateTable<FakeImages>>;

pub(super) struct TableStage {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    pub(super) list: Rc<FakeImportList>,
    pub(super) slot: Entity<ImportListSlot>,
    pub(super) rows: Entity<ImportRows>,
    environment: ImportListRowEnvironment<FakeImages>,
    actions: ImportListEntryActions,
    asked: Asked,
    /// The failed reads that the slot reported.
    pub(super) reported: Rc<RefCell<Vec<BridgeError>>>,
    table: Rc<RefCell<Option<Table>>>,
    _directory: tempfile::TempDir,
}

impl TableStage {
    /// A settled window over the table of a list of `fixtures`.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    pub(super) async fn open(fixtures: FakeImportListFixtures) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let list = FakeImportList::new(line.clone(), fixtures);
        let handle = Rc::new(list.handle());
        let count = UnansweredCount::default();
        let awaited = count.clone();
        app.also_await(move |_| awaited.value());

        let table: Rc<RefCell<Option<Table>>> = Rc::default();
        let drawn = table.clone();
        let (window, menus) = stage::stacked(&app, move |_, _, _| {
            div().w(px(WIDTH)).h(px(HEIGHT)).children(drawn.borrow().clone()).into_any_element()
        })
        .await;

        let directory = tempfile::tempdir().unwrap();
        let preferences = BrowseSortPreferences::new(directory.path());
        let images = ImageStore::new(Arc::new(FakeImages::new(line)), app.cx.executor());
        let reported: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let reports = reported.clone();
        let (slot, rows, environment) = app.cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let selection = cx.new(|_| {
                ImportSelection::new(handle.clone(), count.clone(), Rc::new(|_, _| {}), |error| {
                    panic!("{error}")
                })
            });
            let store = cx.new(|_| ImportStore::default());
            let percents = store.read(cx).import_percents().clone();
            let (slot, rows) = ImportListSlot::new(
                handle,
                store,
                ui,
                selection,
                preferences.clone(),
                preferences.import_order().unwrap(),
                count,
                Rc::new(move |error, _| reports.borrow_mut().push(error)),
                |error| panic!("{error}"),
                cx,
            );
            let environment = ImportListRowEnvironment::new(
                GpuiWindowTheme::fixed(stage::theme(), cx),
                cx.new(|_| english()),
                images,
                percents,
                cx.new(|_| OutboxStore::new(false)),
                menus,
            );
            (slot, rows, environment)
        });
        slot.update(&mut app.cx, ImportListSlot::show);

        let asked = Asked::default();
        let actions = actions(&asked, &Rc::default());
        let mut stage = Self {
            app,
            window,
            list,
            slot,
            rows,
            environment,
            actions,
            asked,
            reported,
            table,
            _directory: directory,
        };
        stage.app.settle().unwrap();
        stage.mount();
        stage
    }

    /// Draw a table of the list, as the sidebar does when the list comes on screen.
    pub(super) fn mount(&mut self) {
        let (environment, actions) = (self.environment.clone(), self.actions.clone());
        let (slot, rows) = (self.slot.clone(), self.rows.clone());
        let table = self.app.cx.update(|cx| {
            cx.new(|cx| ImportCandidateTable::new(environment, actions, slot, rows, Vec::new(), cx))
        });
        *self.table.borrow_mut() = Some(table);
        self.redraw();
    }

    /// Take the table off the screen.
    pub(super) fn unmount(&mut self) {
        *self.table.borrow_mut() = None;
        self.redraw();
    }

    fn redraw(&mut self) {
        self.window.visual.update(|window, _| window.refresh());
        self.app.settle().unwrap();
    }

    pub(super) fn show_selected(&mut self, selected: ImportKeys) {
        let table = self.table.borrow().clone().expect("the table is on screen");
        table.update(&mut self.app.cx, |table, cx| table.show_selected(selected, cx));
        self.app.settle().unwrap();
    }

    /// The fake list is `rows` now, and the screen has taken them.
    pub(super) fn deliver(&mut self, rows: Vec<BridgeImportListItem>) {
        self.list.deliver(&request(), page(rows));
        self.app.settle().unwrap();
    }

    /// Run `action` within `budget`, and answer what the window drew.
    pub(super) fn counted(
        &mut self,
        budget: WorkBudget,
        action: impl FnOnce(&mut Self),
    ) -> std::collections::HashMap<WindowId, WindowWork> {
        self.app.settle().unwrap();
        self.app.take_work();
        action(self);
        self.app.settle().unwrap();
        let work = self.app.take_work();
        budget.check(&work).unwrap_or_else(|error| panic!("{error}"));
        work
    }

    /// One turn of the wheel that moves the rows up by `by`, or down when it is negative.
    pub(super) fn wheel(&mut self, by: Pixels) {
        self.window.visual.simulate_event(ScrollEvent {
            position: point(px(WIDTH / 2.), px(HEIGHT / 2.)),
            delta: ScrollDelta::Pixels(point(px(0.), -by)),
            ..Default::default()
        });
        self.app.cx.run_until_parked();
    }

    /// Scroll `by` further down the list, a turn of the wheel at a time.
    pub(super) fn scroll(&mut self, by: Pixels) {
        let mut left = by;
        while left != px(0.) {
            let step = left.min(px(100.)).max(px(-100.));
            self.wheel(step);
            left -= step;
        }
        self.app.settle().unwrap();
    }

    /// Scroll releases' rows until the one at `position` is on top.
    pub(super) fn scroll_to_release(&mut self, position: usize) {
        self.scroll(ImportCandidateTableLayout::row_height() * position as f32);
    }

    pub(super) fn place(&self) -> ImportListPlace {
        self.slot.read_with(&self.app.cx, |slot, _| slot.place().clone())
    }

    /// Where the words `text` are painted in the table, from its top, when they are.
    pub(super) fn painted_at(&mut self, text: &str) -> Vec<Pixels> {
        let painted = self.window.painted_texts();
        let shown = painted.into_iter().filter(|(words, _)| words == text);
        shown.map(|(_, bounds)| bounds.top()).collect()
    }

    /// Where the words `text` are painted, which the table shows once.
    pub(super) fn top_of(&mut self, text: &str) -> Pixels {
        match self.painted_at(text)[..] {
            [top] => top,
            ref tops => panic!("{text} is painted at {tops:?}"),
        }
    }

    /// The accessibility nodes with `role`, in reading order, by their names.
    pub(super) fn names(&mut self, role: &str) -> Vec<String> {
        names(&mut self.window, role)
    }

    pub(super) fn click_at(&mut self, at: Point<Pixels>) {
        self.window.visual.simulate_click(at, Modifiers::none());
        self.app.settle().unwrap();
    }

    /// The arguments of each call of the fake's `name` so far.
    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        let calls = self.app.host.line.calls();
        calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
    }

    /// What the rows' handlers heard since the last call.
    pub(super) fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.borrow_mut())
    }

    pub(super) fn finish(mut self) {
        assert_eq!(*self.reported.borrow(), []);
        self.unmount();
        self.window.visual.update(|window, _| window.remove_window());
        let ends = self.slot.update(&mut self.app.cx, |slot, cx| slot.suspend(cx));
        drop(ends);
        self.app.settle().unwrap();
        self.app.finish();
    }
}

/// How many times each view named `view` rendered, over its instances.
pub(super) fn renders(work: &std::collections::HashMap<WindowId, WindowWork>, view: &str) -> usize {
    let windows = work.values();
    let instances = windows
        .flat_map(|window| &window.renders)
        .filter(|(name, _)| name.ends_with(view) || name.contains(&format!("{view}<")));
    instances.flat_map(|(_, instances)| instances.values()).sum()
}
