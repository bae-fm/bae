//! What the stages that draw the import list share: the list, the stores that read it, the
//! count of the answers it owes and the turns of the wheel.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::{stage, test_strings::english, FakeApp};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, theme::GpuiWindowTheme, BridgeError,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::{OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::{FakeImages, FakeImportList, FakeImportListFixtures};
use bae_gpui_import_window::ImportListRowEnvironment;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    import_list_slot::{ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, App, AppContext, Entity, Pixels, Point, ScrollDelta, ScrollEvent, WindowId};

pub struct ListParts {
    pub list: Rc<FakeImportList>,
    pub slot: Entity<ImportListSlot>,
    pub rows: Entity<ImportRows>,
    pub store: Entity<ImportStore>,
    pub ui: Entity<UiStore>,
    pub alert: Entity<AppErrorAlert>,
    pub selection: Entity<ImportSelection>,
    pub environment: ImportListRowEnvironment<FakeImages>,
    /// The uploads a Done row's line follows, which the environment reads.
    pub outbox: Entity<OutboxStore>,
    /// Loads the rows' pictures, and answers them.
    pub images: ImageStore<FakeImages>,
    pub pictures: Arc<FakeImages>,
    /// The window's theme and words, which the environment draws the rows with.
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    pub count: UnansweredCount,
    /// The failed reads that the slot reported.
    pub reported: Rc<RefCell<Vec<BridgeError>>>,
    /// Where the list keeps the device's preferences.
    pub directory: tempfile::TempDir,
}

impl ListParts {
    /// The list of `fixtures`, which the slot has not shown yet, in a window with `menus`.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    pub fn new(
        app: &mut FakeApp,
        menus: Entity<Presentations>,
        fixtures: FakeImportListFixtures,
    ) -> Self {
        let line = app.host.line.clone();
        let list = FakeImportList::new(line.clone(), fixtures);
        let handle = Rc::new(list.handle());
        let count = UnansweredCount::default();
        let awaited = count.clone();
        app.also_await(move |_| awaited.value());

        let directory = tempfile::tempdir().unwrap();
        let preferences = BrowseSortPreferences::new(directory.path());
        let pictures = Arc::new(FakeImages::new(line));
        let images = ImageStore::new(pictures.clone(), app.cx.executor());
        let kept = images.clone();
        let reported: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let reports = reported.clone();
        let (theme, strings) =
            app.cx.update(|cx| (GpuiWindowTheme::fixed(stage::theme(), cx), cx.new(|_| english())));
        let words = (theme.clone(), strings.clone());
        let (slot, rows, store, ui, alert, selection, environment, outbox) = app.cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
            // What the selection words itself goes to the window's alert, as in the app.
            let shown = alert.clone();
            let show = move |error: DisplayError, cx: &mut App| {
                shown.update(cx, |alert, cx| {
                    let window = alert.last_used().expect("the stage's window has an alert");
                    alert.report(window, error, None, cx);
                });
            };
            let selection = cx.new(|_| {
                ImportSelection::new(
                    handle.clone(),
                    count.clone(),
                    Rc::new(|_, _| {}),
                    strings.clone(),
                    Rc::new(show),
                    |error| panic!("{error}"),
                    |detail| panic!("{detail}"),
                )
            });
            let store = cx.new(|_| ImportStore::default());
            let percents = store.read(cx).import_percents().clone();
            let (slot, rows) = ImportListSlot::new(
                handle,
                store.clone(),
                ui.clone(),
                selection.clone(),
                preferences.clone(),
                preferences.import_order().unwrap(),
                count.clone(),
                Rc::new(move |error, _| reports.borrow_mut().push(error)),
                |error| panic!("{error}"),
                cx,
            );
            let outbox = cx.new(|_| OutboxStore::new(false));
            let environment = ImportListRowEnvironment::new(
                words.0,
                words.1,
                images,
                percents,
                outbox.clone(),
                menus,
            );
            (slot, rows, store, ui, alert, selection, environment, outbox)
        });
        Self {
            list,
            slot,
            rows,
            store,
            ui,
            alert,
            selection,
            environment,
            outbox,
            images: kept,
            pictures,
            theme,
            strings,
            count,
            reported,
            directory,
        }
    }
}

/// Run `action` on `stage`, whose app `app` answers, within `budget`, and answer what its
/// windows drew.
pub fn counted<Stage>(
    stage: &mut Stage,
    app: fn(&mut Stage) -> &mut FakeApp,
    budget: WorkBudget,
    action: impl FnOnce(&mut Stage),
) -> std::collections::HashMap<WindowId, bae_gpui_bae_kit_views::view_work_counter::WindowWork> {
    app(stage).settle().unwrap();
    app(stage).take_work();
    action(stage);
    app(stage).settle().unwrap();
    let work = app(stage).take_work();
    budget.check(&work).unwrap_or_else(|error| panic!("{error}"));
    work
}

/// One turn of the wheel in `window`, the pointer at `at`, that moves the rows up by `by`, or
/// down when it is negative.
pub fn wheel(window: &mut HarnessWindow, app: &mut FakeApp, at: Point<Pixels>, by: Pixels) {
    window.visual.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), -by)),
        ..Default::default()
    });
    app.cx.run_until_parked();
}

/// Scroll the rows under `at` `by` further down, or up when it is negative, a turn of the wheel
/// at a time.
pub fn scroll(window: &mut HarnessWindow, app: &mut FakeApp, at: Point<Pixels>, by: Pixels) {
    let mut left = by;
    while left != px(0.) {
        let step = left.min(px(100.)).max(px(-100.));
        wheel(window, app, at, step);
        left -= step;
    }
    app.settle().unwrap();
}

/// The arguments of each call of the fake's `name` so far.
pub fn calls(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls();
    calls.iter().filter(|call| call.name == name).map(|call| call.arguments.clone()).collect()
}
