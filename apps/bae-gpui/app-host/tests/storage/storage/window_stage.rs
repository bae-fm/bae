//! The Storage Manager window over a fake library, with the Mac fixture's four releases.

use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    time::SystemTime,
};

use bae_gpui::storage_list_failed;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::DesktopTimeZone,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeError, BridgeHeldStorageSelection, BridgeReleaseStorageAction, BridgeStorageInspector,
    BridgeStorageRow, BridgeStorageRowStatus, BridgeStorageSelection, BridgeStorageSoleRelease,
    BridgeTransfersFastValueChange, LibraryHome, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, ImageStore, LibrarySessionHandle, PreparedLibrary, StorageManagerStore,
};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::focus;
use bae_gpui_fake_core::{
    fake_config, fake_storage_row, Answers, FakeLibrary, FakeOutbox, FakeReleaseEditor,
    FakeStorage, FakeStream, OwedAnswers,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, output_store::OutputStore,
    outputs::Outputs, settings_navigation::SettingsNavigation, ui_store::UiStore,
};
use bae_gpui_storage_manager::{
    ChooseFolder, GpuiStorageWindow, StorageWindowApp, StorageWindowLibrary,
};
use bae_gpui_test_support::panicking_bug_reports;
use gpui::{
    AnyWindowHandle, AppContext, Bounds, Entity, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, Pixels, PlatformInput, Point, Subscription,
};

use super::inspector_window::{file, inspector};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    storage_fixtures::ranges_over,
    test_strings::strings_in,
};
use bae_gpui_work_budgets::WorkBudget;

/// The releases a window's list answers with.
pub(super) type ListedRows = Arc<Mutex<Vec<BridgeStorageRow>>>;

/// The id of the release titled `Album 0<index>`.
pub(super) fn id(index: usize) -> String {
    format!("rel-row-{index}")
}

fn row(
    index: usize,
    status: BridgeStorageRowStatus,
    actions: &[BridgeReleaseStorageAction],
    files: i64,
    size: u64,
) -> BridgeStorageRow {
    let title = format!("Album 0{index}");
    let artist = format!("Artist 0{index}");
    let mut row = fake_storage_row(&id(index), &title, &artist, status);
    row.release.storage_actions = actions.to_vec();
    row.release.file_count = files;
    row.release.total_size = size;
    row
}

/// The releases of the Mac's Storage manager fixture, by album title.
pub(super) fn rows() -> Vec<BridgeStorageRow> {
    use BridgeReleaseStorageAction::{MoveToThisDevice, Pin, Unpin, Upload};
    use BridgeStorageRowStatus::{InStorage, OnOneDevice, Pinned};
    vec![
        row(1, OnOneDevice, &[Upload], 2, 30_000_000),
        row(2, InStorage, &[Pin, MoveToThisDevice], 3, 90_000_000),
        row(3, Pinned, &[Unpin, MoveToThisDevice], 1, 10_000_000),
        row(4, OnOneDevice, &[Upload], 4, 200_000_000),
    ]
}

/// Core's answer to a selection of `releases`, all of which the list has.
pub(super) fn answered(releases: &[usize]) -> BridgeStorageSelection {
    let ids: Vec<String> = releases.iter().map(|index| id(*index)).collect();
    let held = (!ids.is_empty()).then(|| BridgeHeldStorageSelection {
        release_ids: ids.clone(),
        release_count: ids.len().try_into().unwrap(),
        sole: (releases.len() == 1).then(|| BridgeStorageSoleRelease {
            release_id: ids[0].clone(),
            album_title: format!("Album 0{}", releases[0]),
        }),
        actions: vec![BridgeReleaseStorageAction::Upload],
        cancel_only: false,
    });
    BridgeStorageSelection { asked: ids, held }
}

/// Run `window` until it parks, handing on each answer core owes until none is left.
pub(super) fn hand_on(window: &mut bae_gpui_app_test_support::HarnessWindow, line: &OwedAnswers) {
    window.visual.run_until_parked();
    while line.hand_on_next() {
        window.visual.run_until_parked();
    }
}

pub(super) struct WindowStage {
    pub window: ComponentWindow<GpuiStorageWindow>,
    pub storage: FakeStorage,
    pub manager: Entity<StorageManagerStore>,
    pub alert: Entity<AppErrorAlert>,
    /// The device's zone, which starts at UTC.
    pub zone: Entity<DeviceTimeZone>,
    /// Whether the test opened the inspector, which then reads each sole release selected.
    pub inspecting: bool,
    /// The releases' upload progress that core pushes.
    pub uploads: Arc<FakeStream<BridgeTransfersFastValueChange>>,
    /// The failures the store reported, which the window's alert shows.
    pub errors: Rc<RefCell<Vec<BridgeError>>>,
    _feeds: Box<dyn std::any::Any>,
    /// The library that the window reaches, through which a test answers its commands.
    pub library: Arc<FakeLibrary>,
    /// Where the library is kept.
    pub home: Entity<LibraryHome>,
    /// Where the window keeps its columns, deleted with the test.
    preferences: tempfile::TempDir,
}

impl WindowStage {
    pub(super) async fn open() -> Self {
        Self::answering(None).await
    }

    /// The window whose list answers each request with what `answers` gives.
    pub(super) async fn answering(answers: Option<Answers>) -> Self {
        Self::opening(answers, None, &[]).await
    }

    /// The window over a list of `rows`, which the test changes through what this answers.
    pub(super) async fn listing(rows: Vec<BridgeStorageRow>) -> (Self, ListedRows) {
        let listed = ListedRows::new(Mutex::new(rows));
        let read = listed.clone();
        let answers: Answers = Arc::new(move |_| read.lock().unwrap().clone());
        (Self::answering(Some(answers)).await, listed)
    }

    /// Have the list answer `rows`, which put another release on top, and send `event` once the
    /// list's rows have that release there, before the window draws it. Then hand on the
    /// selection's answer of `selected`.
    pub(super) fn send_before_drawing(
        &mut self,
        listed: &ListedRows,
        rows: Vec<BridgeStorageRow>,
        event: PlatformInput,
        selected: &[usize],
    ) {
        let top = rows[0].release.id.clone();
        *listed.lock().unwrap() = rows;
        let window: AnyWindowHandle = self.window.window.into();
        let manager = self.manager.clone();
        let sent: Rc<Cell<bool>> = Rc::default();
        let seen = sent.clone();
        let observing = self.window.app.cx.new(|cx| {
            StorageManagerStore::observe_list(
                &manager.clone(),
                move |_: &mut Option<Subscription>, cx| {
                    let row = manager.read(cx).row(0, cx);
                    if seen.get() || row.map(|row| row.release.id.as_str()) != Some(top.as_str()) {
                        return;
                    }
                    seen.set(true);
                    let event = event.clone();
                    window
                        .update(cx, |_, window, cx| window.dispatch_event(event, cx))
                        .expect("the window is open");
                },
                cx,
            )
        });
        let storage = self.storage.clone();
        let line = self.window.app.host.line.clone();
        let budget = WorkBudget::discrete("Act on a row as a release arrives on top").allow_draws(
            5,
            "The new rows, their count, the act, the rows it shows and the selection's answer",
        );
        self.window.counted(budget, |input| {
            storage.list_changed();
            hand_on(input, &line);
            storage.selection_read().owe(Ok(answered(selected)));
        });
        assert!(sent.get(), "the rows never had the new release on top");
        drop(observing);
    }

    /// The window over a store that an earlier window left the releases `selected` in, whose
    /// first count read fails with `failure`.
    pub(super) async fn opening(
        answers: Option<Answers>,
        failure: Option<BridgeError>,
        selected: &[usize],
    ) -> Self {
        Self::opening_in("en-US", answers, failure, selected).await
    }

    /// [`Self::opening`] with the app's strings in `language`.
    #[expect(
        clippy::disallowed_methods,
        reason = "the test uses a temporary device preferences directory"
    )]
    pub(super) async fn opening_in(
        language: &'static str,
        answers: Option<Answers>,
        failure: Option<BridgeError>,
        selected: &[usize],
    ) -> Self {
        let (sent, received) = std::sync::mpsc::channel();
        let mut window = ComponentWindow::open({
            move |window, cx| {
                focus::bind_keys(cx);
                let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
                let strings = strings_in(language).into_entity(cx);
                let alert = cx.new(AppErrorAlert::new);
                let id = window.window_handle().window_id();
                alert.update(cx, |alert, cx| alert.place_pending(id, cx));
                sent.send(alert.clone()).expect("the test takes the alert");
                let app = StorageWindowApp {
                    strings,
                    theme,
                    bundled_fonts: true,
                    alert,
                    report_bug: Rc::new(|bug| panic!("{bug}")),
                };
                GpuiStorageWindow::new(app, window, cx)
            }
        })
        .await;
        let alert = received.try_recv().expect("the window made its alert");
        window.input.resize(GpuiStorageWindow::content_size());

        let line = window.app.host.line.clone();
        let mut storage = FakeStorage::new(line.clone());
        storage.rows = rows();
        storage.ranges = Some(ranges_over(rows()));
        storage.total_size = 330_000_000;
        storage.answers = answers;
        *storage.count_failure.lock().unwrap() = failure;
        let selected: BTreeSet<String> = selected.iter().map(|index| id(*index)).collect();
        let errors: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let reported = errors.clone();
        let library = FakeLibrary::new("storage");
        let save_preset = library.seed.as_ref().unwrap().saving.last_save_preset.clone();
        let library = Arc::new(library);
        let handle = window.app.host.prepared(library.clone()).open(false).unwrap();
        let count = UnansweredCount::default();
        let awaited = count.clone();
        window.app.also_await(move |_| awaited.value());
        let preferences = tempfile::tempdir().unwrap();
        let fake = FakeOutbox::new(&line);
        let uploads = fake.releases.clone();
        let outbox = window.app.cx.new(|_| OutboxStore::new(false));
        let feeds = outbox.read_with(&window.app.cx, |store, cx| {
            store.feed_transfers(
                fake.releases.clone(),
                fake.total.clone(),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                |error, _| panic!("{error}"),
                cx,
            )
        });
        let reads = storage.clone();
        let inspector_reads = storage.clone();
        let time_zone = DeviceTimeZone::default();
        time_zone.set(Some(DesktopTimeZone::UTC));
        let zone = window.app.cx.new(|_| time_zone);
        let time_zone = zone.clone();
        let release_editor = Arc::new(FakeReleaseEditor::new(line));
        let folder: PathBuf = preferences.path().to_owned();
        let alerted = alert.clone();
        let view = window.window;
        let home = window.app.cx.new(|_| LibraryHome::Cloud);
        let kept = home.clone();
        let manager = window
            .app
            .cx
            .update(|cx| {
                view.update(cx, |view, window, cx| {
                    let ui = cx.new(|cx| UiStore::new(alerted.clone(), cx));
                    let strings = strings_in(language).into_entity(cx);
                    let shown_in = window.window_handle().window_id();
                    let failed = storage_list_failed(&ui, &strings, &alerted, shown_in, cx);
                    let manager = cx.new(|_| {
                        StorageManagerStore::new(
                            reads.manager_reads(),
                            count.clone(),
                            move |error| {
                                reported.borrow_mut().push(error.clone());
                                failed(error)
                            },
                        )
                    });
                    manager.update(cx, |manager, cx| manager.select(selected, cx));
                    let choose_folder: ChooseFolder = Rc::new(|_, _, _, _| Some(Ok(())));
                    let images = ImageStore::new(handle.clone(), cx.background_executor().clone());
                    let library = StorageWindowLibrary {
                        inspector_reads: Box::new(move || inspector_reads.reads()),
                        release_editor,
                        sync: LibrarySessionHandle::sync(handle.as_ref()),
                        downloads: handle.downloads(),
                        outputs: cx
                            .new(|_| Outputs::new(handle.outputs(), panicking_bug_reports())),
                        home: kept,
                        config: cx.new(|_| fake_config("storage")),
                        last_save_preset: cx.new(|_| save_preset),
                        time_zone,
                        outbox,
                        download_store: cx.new(|_| DownloadStore::default()),
                        output_store: cx.new(|_| OutputStore::default()),
                        ui,
                        settings: cx.new(|_| SettingsNavigation::default()),
                        open_settings: Rc::new(|_, _| {}),
                        choose_folder,
                        show_in_file_manager: Rc::new(|_, _, _| panic!("no file is shown")),
                        preferences: folder,
                        clock: Rc::new(|| SystemTime::UNIX_EPOCH),
                    };
                    view.open_library(manager.clone(), images, count, library, window, cx);
                    manager
                })
            })
            .unwrap();
        window.app.cx.run_until_parked();
        storage.selection_read().owe(Ok(answered(&[])));
        window.app.settle().unwrap();
        let (inspecting, _feeds) = (false, Box::new(feeds));
        Self {
            window,
            storage,
            manager,
            alert,
            zone,
            inspecting,
            uploads,
            errors,
            _feeds,
            library,
            home,
            preferences,
        }
    }

    /// The places of the rows the window shows selected, from the top. The read activates the
    /// window's accessibility tree, so a test asks after its measured work.
    pub(super) fn selected_rows(&mut self) -> Vec<usize> {
        self.window.input.activate_accessibility();
        self.window.app.settle().unwrap();
        Self::drawn_selected_rows(&mut self.window.input)
    }

    /// The places of the rows the last frame shows selected, from the top, with accessibility
    /// active. A test whose core still owes an answer reads these, as the app cannot settle.
    pub(super) fn drawn_selected_rows(
        input: &mut bae_gpui_app_test_support::HarnessWindow,
    ) -> Vec<usize> {
        let tree = input.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let selected = nodes
            .values()
            .filter(|node| node["aria"]["role"] == "Row" && node["aria"]["selected"] == true);
        let mut places: Vec<usize> = selected
            .map(|node| {
                let element = node["element_id"].as_str().expect("a row has a stable id");
                let digits: String = element.chars().filter(char::is_ascii_digit).collect();
                digits.parse().expect("a row's id ends in its place")
            })
            .collect();
        places.sort_unstable();
        places
    }

    /// The middle of the painted text `text`.
    pub(super) fn point_of(&mut self, text: &str) -> Point<Pixels> {
        self.bounds_of(text).center()
    }

    pub(super) fn bounds_of(&mut self, text: &str) -> Bounds<Pixels> {
        let texts = self.window.input.painted_texts();
        let painted = texts.iter().find(|(painted, _)| painted == text);
        painted.unwrap_or_else(|| panic!("The window paints no {text:?}: {texts:?}")).1
    }

    /// The albums' titles the list shows, from the top.
    pub(super) fn shown_titles(&mut self) -> Vec<String> {
        let titles = self.window.input.placed_texts("Album ");
        titles.into_iter().map(|(title, _)| title).collect()
    }

    /// Press the left button at `at` with `modifiers` held, as the press that is the
    /// `click_count`th of its run.
    pub(super) fn press(
        input: &mut bae_gpui_app_test_support::HarnessWindow,
        at: Point<Pixels>,
        modifiers: Modifiers,
        click_count: usize,
    ) {
        let button = MouseButton::Left;
        input.visual.simulate_event(MouseDownEvent {
            position: at,
            button,
            modifiers,
            click_count,
            first_mouse: false,
        });
        input.visual.simulate_event(MouseUpEvent { position: at, button, modifiers, click_count });
    }

    /// Press and release the right button at `at`, which opens the menu of the row there.
    pub(super) fn right_click(
        input: &mut bae_gpui_app_test_support::HarnessWindow,
        at: Point<Pixels>,
    ) {
        input.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        input.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    }

    /// Click the row of `album` with `modifiers` and have core answer the selection with
    /// `selection`, within a budget of `answers` separate visible answers.
    pub(super) fn click_release(
        &mut self,
        album: &str,
        modifiers: Modifiers,
        selection: BridgeStorageSelection,
        answers: usize,
    ) {
        let at = self.point_of(album);
        let storage = self.storage.clone();
        let line = self.window.app.host.line.clone();
        let inspecting = self.inspecting;
        // The fake answers the inspector's read of none or several releases itself.
        let alone = selection.asked.len() == 1;
        let sole = selection.held.as_ref().and_then(|held| held.sole.clone());
        let budget = WorkBudget::discrete("Click a release")
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.window.counted(budget, |input| {
            Self::press(input, at, modifiers, 1);
            // A click with Shift asks core for the range before it selects.
            hand_on(input, &line);
            storage.selection_read().owe(Ok(selection));
            // The inspector's read asks about the selection beside the selection's read.
            hand_on(input, &line);
            if inspecting && alone {
                Self::owe_inspector(&storage, sole.map(|sole| sole.release_id));
            }
        });
    }

    /// Press the menu button on the row of `album` and let the menu open, within a budget of
    /// `answers` separate visible answers. The row is release `index`, which the press selects
    /// while it is outside the selection.
    pub(super) fn open_menu(&mut self, album: &str, index: usize, answers: usize) {
        let at = self.point_of(album);
        let storage = self.storage.clone();
        let budget = WorkBudget::discrete("Open a row's menu")
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.window.counted(budget, |input| {
            Self::right_click(input, at);
            input.visual.run_until_parked();
            storage.selection_read().owe(Ok(answered(&[index])));
        });
    }

    /// Click the painted `words`, as a menu line, within a budget of `answers` more draws.
    pub(super) fn choose(&mut self, label: &'static str, words: &str, answers: usize) {
        let at = self.point_of(words);
        let budget = WorkBudget::discrete(label)
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.window.counted(budget, |input| input.visual.simulate_click(at, Modifiers::none()));
    }

    /// Click the control `id` of the question the window asks, which closes the question.
    pub(super) fn answer_question(&mut self, label: &'static str, id: &'static str) {
        let budget = WorkBudget::discrete(label)
            .allow_draws(3, "GPUI draws the press, the release and the closed question");
        self.window.counted(budget, |input| input.click(id));
        self.assert_question_closed();
    }

    /// The window asks no question.
    pub(super) fn assert_question_closed(&mut self) {
        assert!(!self.window.shows("alert-answer-0"), "the question stays open");
    }

    /// Where the footer paints its count of `releases` releases.
    pub(super) fn footer_count(&mut self, releases: usize) -> Bounds<Pixels> {
        let start = format!("{releases} releases");
        let painted = self.window.input.painted_texts();
        let footer = painted.iter().find(|(text, _)| text.starts_with(&start));
        footer.expect("the footer counts the releases").1
    }

    /// Owe the inspector's read its answer: `release`, which has one file named after its id,
    /// or none.
    pub(super) fn owe_inspector(storage: &FakeStorage, release: Option<String>) {
        storage.answer_inspector(release.map(|release_id| {
            let value = inspector(Vec::new(), vec![file(&release_id)]);
            BridgeStorageInspector { release_id, ..value }
        }));
    }

    /// The arguments of each call `name` that core received.
    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.window.calls(name)
    }

    /// Send `input`, which asks for another list, hand on the list's answers and then the
    /// selection's.
    pub(super) fn ask(
        &mut self,
        label: &'static str,
        input: impl FnOnce(&mut bae_gpui_app_test_support::HarnessWindow),
    ) {
        self.ask_answering(label, &[], input);
    }

    /// [`Self::ask`], where core's answer of the selection has the releases `selected`.
    pub(super) fn ask_answering(
        &mut self,
        label: &'static str,
        selected: &[usize],
        input: impl FnOnce(&mut bae_gpui_app_test_support::HarnessWindow),
    ) {
        let storage = self.storage.clone();
        let line = self.window.app.host.line.clone();
        let budget = WorkBudget::discrete(label).allow_draws(
            5,
            "The press, the release, the list, its count and the selection's answer",
        );
        self.window.counted(budget, |window| {
            input(window);
            // Core is asked about the new list's selection once the list has its rows.
            hand_on(window, &line);
            storage.selection_read().owe(Ok(answered(selected)));
        });
    }

    pub(super) fn finish(self) {
        let Self { window, manager, preferences, uploads, errors, _feeds, .. } = self;
        let unread = errors.take();
        assert!(unread.is_empty(), "{unread:?}");
        drop(manager);
        drop((uploads, _feeds));
        window.finish();
        drop(preferences);
    }
}
