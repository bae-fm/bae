use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, diagnostics::BugReports, theme::GpuiWindowTheme,
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangeState, BridgeAdminChanges,
    BridgeError, BridgeErrorCategory, BridgeMemberRef, BridgeMemberRole, BridgeRatingSystem,
    BridgeRatingSystems, BridgeRecordedStorage, BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, Library, LibrarySessionHandle, MembershipStore, PreparedLibrary, SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{
    fake_alone, fake_config, fake_with_other_person, with_storage, FakeAppHandle, FakeLibrary,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    file_manager::{FileManagerError, OpenFolder},
    library_name_store::LibraryNameStore,
    rating_systems_store::RatingSystemsStore,
    ui_store::UiStore,
};
use bae_gpui_settings_window::{
    FolderOpener, GpuiSettingsLibrary, LibraryPaneCaller, LibraryPaneStores, LibrarySettingsStores,
    SettingsPaneParts,
};
use bae_gpui_work_budgets::{self as budgets, WorkBudget};
use gpui::{
    div, App, AppContext, Context, Empty, Entity, IntoElement, ParentElement, Render, Styled, Task,
    TestAppContext, Window, WindowHandle,
};

use super::Settings;
use crate::{stage::theme, test_strings::english, FakeApp};

/// A library on this computer alone, whose person can change its rating systems.
fn library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.ratings = Ok(BridgeRatingSystems {
        albums: BridgeRatingSystem::Stars,
        tracks: BridgeRatingSystem::Stars,
        can_change: true,
    });
    library
}

/// A library that syncs to S3, with two people.
fn synced_library() -> FakeLibrary {
    let mut library = library();
    library.seed = Ok(with_storage(BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::S3 {
            bucket: "my-bucket".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        access: None,
    }));
    library.set_members(Ok(fake_with_other_person()));
    library
}

fn busy() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "Test busy read".into(),
    }
}

fn refusal() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test write refusal".into(),
    }
}

/// The Settings window of `library` on its Library pane.
async fn open_pane(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.window.click("settings-pane-1");
    settings.app.settle().expect("the Library pane reads");
    settings
}

/// How often the fake core was asked for `name`.
fn asked(settings: &Settings, name: &str) -> usize {
    settings.writes(name).len()
}

mod set_up_cloud_home_opens_the_sheet {
    use super::*;

    #[gpui::test]
    async fn in_the_settings_window(_cx: &mut TestAppContext) {
        let mut settings = open_pane(library()).await;
        let texts = settings.texts();
        assert!(texts.contains(&"Not synced".to_string()), "{texts:?}");

        let budget = budgets::person_press("set_up_cloud_home_opens_the_sheet");
        settings.interaction(budget, |window| window.click("library-set-up-cloud-home"));

        assert!(settings.texts().contains(&"Set up a cloud home".to_string()));
        assert_eq!(settings.node("Dialog", "Set up a cloud home")["aria"]["role"], "Dialog");
    }

    #[gpui::test]
    async fn on_a_pane_alone(_cx: &mut TestAppContext) {
        let mut pane = PaneWindow::open(library(), Ok(())).await;

        let budget = WorkBudget::discrete("set_up_a_cloud_home_asks_the_caller");
        pane.interaction(budget, |window| window.click("library-set-up-cloud-home"));

        assert_eq!(*pane.asked.borrow(), ["set up"]);
        pane.finish();
    }
}

#[gpui::test]
async fn rename_opens_the_sheet_on_the_name(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library()).await;
    let name = settings.app.host.libraries[0].library.name.clone().expect("the library is named");
    let texts = settings.texts();
    assert!(texts.contains(&name), "{texts:?}");

    let budget = WorkBudget::discrete("rename_opens_the_sheet_on_the_name")
        .allow_draws(4, "the press, the release, the sheet and its field taking the keys");
    settings.interaction(budget, |window| window.click("library-rename"));

    assert_eq!(asked(&settings, "library_name"), 1);
    assert_eq!(settings.node("Dialog", "Rename library")["aria"]["label"], "Rename library");
    let texts = settings.texts();
    let note = "Everyone in the library sees this name.";
    assert!(texts.contains(&note.to_string()), "{texts:?}");
    assert_eq!(settings.node("TextInput", "New name")["aria"]["value"], name.as_str());
    settings.finish();
}

#[gpui::test]
async fn rename_renames_the_library(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library()).await;
    settings.window.click("library-rename");
    settings.app.settle().expect("the sheet opens");
    settings.window.type_text("Renamed");
    settings.app.settle().expect("the field shows the name");
    let reads = asked(&settings, "subscribe_library_name");
    let listed = asked(&settings, "list_libraries");

    let budget = WorkBudget::discrete("rename_renames_the_library")
        .allow_draws(5, "the press, the release, the write's answer and the new name");
    settings.interaction(budget, |window| window.click("library-rename-commit"));

    assert_eq!(settings.writes("rename_library"), ["Renamed"]);
    assert_eq!(asked(&settings, "subscribe_library_name"), reads);
    assert_eq!(asked(&settings, "list_libraries"), listed + 1);
    let texts = settings.texts();
    assert!(!texts.contains(&"Rename library".to_string()), "{texts:?}");
    assert!(texts.contains(&"Renamed".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_refused_rename_shows_in_the_open_sheet(_cx: &mut TestAppContext) {
    let mut library = library();
    library.rename = Err(refusal());
    let mut settings = open_pane(library).await;
    settings.window.click("library-rename");
    settings.app.settle().expect("the sheet opens");
    settings.window.type_text("Renamed");
    settings.app.settle().expect("the field shows the name");
    let listed = asked(&settings, "list_libraries");

    let budget = WorkBudget::discrete("a_refused_rename_shows_in_the_open_sheet")
        .allow_draws(4, "the press, the release and the refusal");
    settings.interaction(budget, |window| window.click("library-rename-commit"));

    assert_eq!(asked(&settings, "list_libraries"), listed);

    assert_eq!(settings.node("TextInput", "New name")["aria"]["value"], "Renamed");
    assert_eq!(settings.window.alert_message(), None);
    assert!(settings.texts().contains(&"Details".to_string()));
    settings.finish();
}

#[gpui::test]
async fn a_refused_rename_shows_in_the_alert_after_its_window_closed(_cx: &mut TestAppContext) {
    let mut library = library();
    library.rename = Err(refusal());
    let mut settings = open_pane(library).await;
    settings.window.click("library-rename");
    settings.app.settle().expect("the sheet opens");
    settings.app.host.line.hold("rename_library");
    settings.window.click("library-rename-commit");
    settings.app.cx.run_until_parked();
    settings.window.visual.update(|window, _| window.remove_window());
    settings.app.cx.run_until_parked();
    assert_eq!(settings.app.shown_error_detail(), None);

    settings.app.host.line.release("rename_library");
    settings.app.settle().expect("the refused write returns");

    assert!(settings.app.shown_error_detail().is_some());
    settings.finish();
}

#[gpui::test]
async fn cancel_closes_the_rename_sheet_without_a_write(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library()).await;
    settings.window.click("library-rename");
    settings.app.settle().expect("the sheet opens");

    let budget = WorkBudget::discrete("cancel_closes_the_rename_sheet_without_a_write");
    settings.interaction(budget, |window| window.click("library-rename-cancel"));

    assert_eq!(asked(&settings, "rename_library"), 0);
    let texts = settings.texts();
    assert!(!texts.contains(&"Rename library".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn cancel_does_nothing_while_the_name_saves(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library()).await;
    settings.window.click("library-rename");
    settings.app.settle().expect("the sheet opens");
    settings.app.host.line.hold("rename_library");
    settings.window.click("library-rename-commit");
    settings.app.cx.run_until_parked();

    settings.window.click("library-rename-cancel");
    settings.app.cx.run_until_parked();

    let texts = settings.texts();
    assert!(texts.contains(&"Rename library".to_string()), "{texts:?}");
    settings.app.host.line.release("rename_library");
    settings.app.settle().expect("the write returns");
    settings.finish();
}

/// A library that syncs, whose rename from this computer the library has.
fn library_with_an_ended_change() -> FakeLibrary {
    let mut library = synced_library();
    library.admin_changes = BridgeAdminChanges {
        changes: vec![BridgeAdminChange {
            operation: 7,
            change: BridgeAdminChangeKind::RenameLibrary { name: "Home".into() },
            state: BridgeAdminChangeState::Done,
        }],
        any: true,
    };
    library
}

#[gpui::test]
async fn dismiss_takes_an_ended_change_off_the_pane(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library_with_an_ended_change()).await;
    let heading = "Changes from this computer".to_string();
    assert!(settings.texts().contains(&heading));

    let budget = WorkBudget::discrete("dismiss_takes_an_ended_change_off_the_pane")
        .allow_draws(5, "the press, the release, Dismiss off, the change leaving and the answer");
    settings.interaction(budget, |window| window.click("admin-change-dismiss-7"));

    assert_eq!(settings.writes("acknowledge_admin_change"), ["7"]);
    let texts = settings.texts();
    assert!(!texts.contains(&heading), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn a_refused_dismiss_shows_why(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open(library_with_an_ended_change(), Ok(())).await;
    pane.handle.settings().members.replies.lock().unwrap().write = Err(refusal());

    let budget = WorkBudget::discrete("a_refused_dismiss_shows_why")
        .allow_draws(4, "the press, the release and the refusal");
    pane.interaction(budget, |window| window.click("admin-change-dismiss-7"));

    let texts = pane.window.painted_texts();
    let shown = |line: &str| texts.iter().any(|(text, _)| text == line);
    assert!(shown("Changes from this computer") && shown("Details"), "{texts:?}");
    pane.finish();
}

#[gpui::test]
async fn a_failed_people_read_keeps_the_admin_changes(_cx: &mut TestAppContext) {
    let library = library_with_an_ended_change();
    library
        .set_members(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure")));
    let mut settings = open_pane(library).await;

    let texts = settings.texts();
    for shown in ["People and devices", "Retry", "Changes from this computer"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.finish();
}

#[gpui::test]
async fn albums_pop_up_asks_for_hearts(_cx: &mut TestAppContext) {
    pop_up_asks_for_hearts("Albums", "settings-ratings-albums", "Albums Heart").await;
}

#[gpui::test]
async fn tracks_pop_up_asks_for_hearts(_cx: &mut TestAppContext) {
    pop_up_asks_for_hearts("Tracks", "settings-ratings-tracks", "Tracks Heart").await;
}

async fn pop_up_asks_for_hearts(label: &str, pop_up: &'static str, write: &str) {
    let mut settings = open_pane(library()).await;
    assert_eq!(settings.chosen(label), "Stars");
    settings.mark_choice(pop_up, "down");
    let reads = asked(&settings, "subscribe_rating_systems");

    let budget = WorkBudget::discrete("pop_up_asks_for_hearts")
        .allow_draws(4, "the press, the release, the write's answer and the new system");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_rating_system"), [write]);
    assert_eq!(asked(&settings, "subscribe_rating_systems"), reads);
    assert_eq!(settings.chosen(label), "Heart");
    settings.finish();
}

#[gpui::test]
async fn a_member_sees_plain_values(_cx: &mut TestAppContext) {
    let mut library = synced_library();
    library.ratings = Ok(BridgeRatingSystems {
        albums: BridgeRatingSystem::Stars,
        tracks: BridgeRatingSystem::Heart,
        can_change: false,
    });
    let mut people = fake_with_other_person();
    people.own.as_mut().expect("the fixture has an owner").membership.role =
        BridgeMemberRole::Member;
    library.set_members(Ok(people));
    let mut settings = open_pane(library).await;
    settings.read_aloud();

    let texts = settings.texts();
    for shown in ["Stars", "Heart", "2 people · 2 devices"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    assert!(!texts.contains(&"Rename…".to_string()), "{texts:?}");
    let tree = settings.window.tree();
    let pop_ups = tree["nodes"]
        .as_object()
        .expect("GPUI reports nodes")
        .values()
        .filter(|node| node["aria"]["label"] == "Albums" || node["aria"]["label"] == "Tracks")
        .count();
    assert_eq!(pop_ups, 0, "{tree}");
    settings.finish();
}

#[gpui::test]
async fn one_person_one_device(_cx: &mut TestAppContext) {
    let library = synced_library();
    library.set_members(Ok(fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: "Ines Hart".into(),
        initials: "IH".into(),
        avatar_version: None,
    })));
    let mut settings = open_pane(library).await;

    let texts = settings.texts();
    assert!(texts.contains(&"1 person · 1 device".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn the_sync_page_goes_back_to_its_row(_cx: &mut TestAppContext) {
    let (row, title) = ("library-sync", "Sync");
    let mut settings = open_pane(library()).await;

    let budget = WorkBudget::discrete("a_row_opens_its_page");
    settings.interaction(budget, |window| window.click(row));
    let texts = settings.texts();
    assert!(texts.contains(&title.to_string()), "{texts:?}");
    assert!(!texts.contains(&"Library folder".to_string()), "{texts:?}");

    let budget = WorkBudget::discrete("back_returns_to_the_pane");
    settings.interaction(budget, |window| window.click("settings-back"));
    assert!(settings.texts().contains(&"Library folder".to_string()));
    settings.read_aloud();
    let node = settings.window.focused_node();
    let element = node["element_id"].as_str().expect("the row has an ID");
    assert_eq!(element, format!("{:?}", gpui::ElementId::from(row)), "{node}");
    settings.finish();
}

/// What the pane's caller was asked for.
type Asked = Rc<RefCell<Vec<String>>>;

/// The pane alone over a fake library, in a window with the sheets and alerts it opens.
struct PaneWindow {
    app: FakeApp,
    window: HarnessWindow,
    handle: Arc<FakeAppHandle>,
    root: WindowHandle<PaneRoot>,
    asked: Asked,
}

struct PaneRoot {
    /// None once another pane is selected.
    pane: Option<Entity<GpuiSettingsLibrary<FakeAppHandle>>>,
    /// What the Settings window keeps for its panes.
    _caller: LibraryPaneCaller,
    presentations: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
}

impl Render for PaneRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let root = div().size_full().children(self.pane.clone()).child(self.presentations.clone());
        ViewWorkCounter::root(root, cx)
    }
}

impl PaneWindow {
    /// The pane of `library`, whose caller's file manager answers `opened`.
    async fn open(library: FakeLibrary, opened: Result<(), FileManagerError>) -> Self {
        Self::open_with(library, Rc::new(move |_, _, _| Task::ready(opened))).await
    }

    /// The pane of `library`, whose caller's file manager is `open_folder`.
    async fn open_with(library: FakeLibrary, open_folder: OpenFolder) -> Self {
        let mut app = FakeApp::open(bae_gpui_fake_core::FakeBridgeHost::empty_device()).await;
        let handle = app.host.prepared(Arc::new(library)).open(false).expect("the library opens");
        let unanswered = UnansweredCount::default();
        let awaited = unanswered.clone();
        app.also_await(move |_| awaited.value());
        let asked = Asked::default();
        let caller = app.cx.update(|cx| caller(&asked, open_folder, cx));
        let session = handle.clone();
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| PaneRoot::new(session, unanswered, caller, window, cx))
            })
        });
        app.cx.run_until_parked();
        let root = opening.await.expect("the test window opened");
        let mut window = HarnessWindow::new(root.into(), &app.cx);
        window.set_viewport();
        app.settle().expect("the pane reads");
        Self { app, window, handle, root, asked }
    }

    fn interaction(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.window;
        self.app.counted(budget, |_| input(window));
    }

    fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.cx.run_until_parked();
        self.handle.close_library(None).expect("the library closes");
        self.app.finish();
    }
}

/// A caller that records what the pane asks of it.
fn caller(asked: &Asked, open_folder: OpenFolder, cx: &mut App) -> LibraryPaneCaller {
    let record = |what: &'static str| {
        let asked = asked.clone();
        move || asked.borrow_mut().push(what.to_string())
    };
    let set_up = record("set up");
    let paths = asked.clone();
    let recorded: OpenFolder = Rc::new(move |path: PathBuf, window, cx| {
        paths.borrow_mut().push(format!("open {}", path.display()));
        open_folder(path, window, cx)
    });
    let people = record("people page");
    let sync = record("sync page");
    LibraryPaneCaller {
        sync_page: Rc::new(move |_, _, _, cx: &mut App| {
            sync();
            cx.new(|_| Empty).into()
        }),
        set_up_cloud_home: Rc::new(move |_, _, _, _| set_up()),
        people_page: Rc::new(move |_, _, cx: &mut App| {
            people();
            cx.new(|_| Empty).into()
        }),
        folders: cx.new(|_| FolderOpener::new(recorded)),
    }
}

impl PaneRoot {
    fn new(
        handle: Arc<FakeAppHandle>,
        unanswered: UnansweredCount,
        caller: LibraryPaneCaller,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let strings = english().into_entity(cx);
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        let presentations = cx
            .new(|cx| Presentations::new(focus, theme.clone(), strings.clone(), true, window, cx));
        let alert = cx.new(AppErrorAlert::new);
        let error_alert = cx.new(|cx| {
            ErrorAlert::new(alert.clone(), presentations.clone(), strings.clone(), window, cx)
        });
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let config = cx.new(|_| fake_config("library-1"));
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let seed = with_storage(BridgeRecordedStorage { location: None, access: None });
        let membership = cx.new(|cx| {
            let mut membership = MembershipStore::new(
                handle.membership_reads(),
                &unanswered,
                reporter.clone(),
                |error| panic!("{error}"),
                cx,
            );
            membership.start(cx);
            membership
        });
        let desktop = LibrarySettingsStores::new(
            cx.new(|_| LibraryNameStore::new(handle.library_name_calls())),
            cx.new(|_| RatingSystemsStore::default()),
            handle.rating_systems_calls(),
        );
        let stores = LibraryPaneStores::new(
            desktop,
            membership,
            SyncStatusStore::new(cx),
            ConfigStore::new(fake_config("library-1"), seed.saving, seed.recorded_storage, cx),
        );
        let parts = SettingsPaneParts::new(
            strings,
            theme,
            presentations.clone(),
            config,
            unanswered,
            ui,
            Rc::new(|operation, error, _| panic!("{operation}: {error}")),
        );
        let library = Rc::new(Library::new(handle, reporter));
        let kept = caller.clone();
        let pane = cx.new(|cx| GpuiSettingsLibrary::new(parts, stores, library, caller, cx));
        Self { pane: Some(pane), _caller: kept, presentations, _error_alert: error_alert }
    }
}

#[gpui::test]
async fn the_sync_row_asks_the_caller_for_its_page(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open(library(), Ok(())).await;

    let budget = WorkBudget::discrete("the_sync_row_asks_the_caller_for_its_page");
    pane.interaction(budget, |window| window.click("library-sync"));

    assert_eq!(*pane.asked.borrow(), ["sync page"]);
    pane.finish();
}

#[gpui::test]
async fn retry_reads_the_name_again_after_it_failed(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open(library(), Ok(())).await;
    let failure = busy();
    let line = failure.localized_line(&english()).expect("a busy read says why");
    pane.handle.settings().personal.publish_library_name(Err(failure));
    pane.app.settle().expect("the failure arrives");
    assert!(pane.window.painted_words().contains(&line));
    pane.handle.settings().personal.answer_next_library_name(Ok("Renamed elsewhere".into()));

    let budget = WorkBudget::discrete("retry_reads_the_name_again_after_it_failed")
        .allow_draws(4, "the press, the release, the notice leaving and the name");
    pane.interaction(budget, |window| window.click("library-name-failed-retry"));

    let words = pane.window.painted_words();
    assert!(words.contains(&"Renamed elsewhere".to_string()), "{words:?}");
    assert!(!words.contains(&line), "{words:?}");
    pane.finish();
}

#[gpui::test]
async fn a_failed_membership_read_offers_no_rename_until_retry(_cx: &mut TestAppContext) {
    let mut library = library();
    let membership = library.membership.clone();
    let failure = busy();
    let line = failure.localized_line(&english()).expect("a busy read says why");
    library.membership = Err(failure);
    let mut settings = open_pane(library).await;
    let words = settings.texts();
    assert!(words.contains(&line), "{words:?}");
    assert!(!words.contains(&"Rename…".to_string()), "{words:?}");
    settings.app.host.libraries[0].answer_next_membership(membership);

    let budget = WorkBudget::discrete("a_failed_membership_read_offers_no_rename_until_retry")
        .allow_draws(4, "the press, the release, the notice leaving and Rename…");
    settings.interaction(budget, |window| window.click("library-role-failed-retry"));

    let words = settings.texts();
    assert!(words.contains(&"Rename…".to_string()), "{words:?}");
    assert!(!words.contains(&line), "{words:?}");
    settings.finish();
}

#[gpui::test]
async fn open_folder_opens_the_library_folder(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open(library(), Ok(())).await;

    let budget = WorkBudget::discrete("open_folder_opens_the_library_folder");
    pane.interaction(budget, |window| window.click("library-open-folder"));

    assert_eq!(*pane.asked.borrow(), ["open /libraries/library-1"]);
    pane.window.activate_accessibility();
    pane.app.settle().expect("the window settles");
    assert_eq!(pane.window.alert_message(), None);
    pane.finish();
}

/// Presses *Open folder* on a pane whose file manager answers `failure`: the pane asks for the
/// library's folder and says `line`.
async fn expect_open_folder_to_say(failure: FileManagerError, line: &str, budget: &'static str) {
    let mut pane = PaneWindow::open(library(), Err(failure)).await;
    pane.window.activate_accessibility();
    pane.app.settle().expect("the window settles");

    let budget =
        WorkBudget::discrete(budget).allow_draws(4, "the press, the release and the alert opening");
    pane.interaction(budget, |window| window.click("library-open-folder"));

    assert_eq!(*pane.asked.borrow(), ["open /libraries/library-1"]);
    assert_eq!(pane.window.alert_message().as_deref(), Some(line));
    pane.finish();
}

#[gpui::test]
async fn a_folder_that_does_not_open_shows_why(_cx: &mut TestAppContext) {
    expect_open_folder_to_say(
        FileManagerError::Failed,
        "Could not show the folder in the file manager.",
        "a_folder_that_does_not_open_shows_why",
    )
    .await;
}

#[gpui::test]
async fn a_folder_that_is_gone_shows_why(_cx: &mut TestAppContext) {
    expect_open_folder_to_say(
        FileManagerError::Missing,
        "The folder is no longer there.",
        "a_folder_that_is_gone_shows_why",
    )
    .await;
}

#[gpui::test]
async fn a_folder_that_fails_after_another_pane_is_selected_shows_why(_cx: &mut TestAppContext) {
    let (answer, answered) = async_channel::bounded(1);
    let open_folder: OpenFolder = Rc::new(move |_, _, cx| {
        let answered = answered.clone();
        cx.spawn(async move |_| answered.recv().await.expect("the test answers"))
    });
    let mut pane = PaneWindow::open_with(library(), open_folder).await;
    pane.window.activate_accessibility();
    pane.window.click("library-open-folder");
    let left = pane.root.update(&mut pane.app.cx, |root, _, cx| {
        root.pane = None;
        cx.notify();
    });
    left.expect("the window is open");
    pane.app.settle().expect("the pane leaves");

    answer.try_send(Err(FileManagerError::Failed)).expect("the folder is still opening");
    pane.app.settle().expect("the system answers");

    assert_eq!(
        pane.window.alert_message().as_deref(),
        Some("Could not show the folder in the file manager.")
    );
    pane.finish();
}
