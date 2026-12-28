//! The whole title bar over a library's stores: what a person does on it, and what it draws
//! again as the library changes.

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use bae_gpui::{
    ActivityParts, GpuiActivityButton, GpuiAvatarButton, GpuiSectionTabs, GpuiTitleBar, MainWindow,
    PersonMenuHandlers, PersonParts, TitleBarParts,
};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::DesktopTimeZone, theme::ThemeSpace, BridgeActivityRing,
    BridgeCloudHome, BridgeMemberRef, BridgeMemberRole, BridgeMembersView, BridgeRingLine,
    BridgeSearchResults, BridgeStorageLocation, BridgeSyncIndicator, BridgeSyncStatusSnapshot,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, ImageStore, LaunchProblems, Library, LibraryProjectionStore,
    LibrarySessionHandle, MembershipStore, PreparedLibrary,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus::{self, SetWindowMaximized},
    shot_elements::Role,
    view_work_counter::{ViewWorkCounter, WindowWork},
    Presentations, WindowAction,
};
use bae_gpui_components::{GpuiSearchField, GpuiWindow, WindowFrame};
use bae_gpui_fake_core::{
    fake_alone, FakeAppHandle, FakeBridgeHost, FakeImages, FakeMemberSettings, FakeSync,
};
use bae_gpui_fixtures::settings::sync_page::dropbox_location;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    network_names::NetworkNames,
    outputs::Outputs,
    settings_navigation::SettingsNavigation,
    subsonic_store::SubsonicStore,
    ui_store::{SidePaneTab, UiStore},
};
use bae_gpui_storage_manager::{QueuePauses, StorageBarLook};
use bae_gpui_test_support::panicking_bug_reports;
use bae_gpui_work_budgets::{activity_push, title_bar_push, WorkBudget};
use gpui::{
    div, point, px, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, Modifiers, MouseButton, MouseDownEvent, ParentElement, Pixels, Render, Styled,
    Task, TestAppContext, Tiling, Window, WindowId,
};

use crate::test_strings::strings_in;
use bae_gpui_app_host::{
    component_window::takes_clicks,
    followed_stores::{follow_library, idle_sources, no_failure, stopped_sources, Followed},
    layer_window::LayerWindow,
    FakeApp,
};

/// The bar over the stack that opens its menu and its panel, in a window that draws its own
/// caption.
struct BarHost {
    bar: GpuiTitleBar<FakeImages>,
    buttons: GpuiWindow,
    stack: Entity<Presentations>,
    root: FocusHandle,
    followed: Followed,
    members: Entity<MembershipStore<FakeMemberSettings>>,
    asked: Rc<RefCell<Vec<Asked>>>,
}

impl Render for BarHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let frame = WindowFrame::Client {
            maximized: false,
            tiling: Tiling::default(),
            resizable: true,
            minimizable: true,
        };
        let bar = self.bar.element(&self.buttons, frame, false, window, cx);
        let content = div().size_full().relative().child(bar).child(self.stack.clone());
        let asked = self.asked.clone();
        let root = focus::window_root(content, &self.root).on_action(
            move |action: &SetWindowMaximized, _, _| {
                asked.borrow_mut().push(Asked::Maximize(action.maximized))
            },
        );
        ViewWorkCounter::root(root, cx)
    }
}

/// What the person's menu asked of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asked {
    SetUpCloudHome,
    AddDevice,
    Invite(BridgeStorageLocation),
    Settings,
    Maximize(bool),
}

struct Bar {
    layers: LayerWindow<BarHost>,
    host: Arc<FakeBridgeHost>,
    sync: Arc<FakeSync>,
    ui: Entity<UiStore>,
    library: Arc<FakeAppHandle>,
    asked: Rc<RefCell<Vec<Asked>>>,
}

/// The one person of a library, with `role`.
fn person(role: BridgeMemberRole) -> BridgeMembersView {
    let mut view = fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: "Ines Hart".into(),
        initials: "IH".into(),
        avatar_version: None,
    });
    view.own.as_mut().expect("the view has its person").membership.role = role;
    view
}

impl Bar {
    async fn open() -> Self {
        Self::open_in("en-US").await
    }

    /// The bar of a computer whose language is `language`.
    async fn open_in(language: &'static str) -> Self {
        let host = Arc::new(FakeBridgeHost::device_with_a_library());
        // The window's app answers on the library's line, so that it settles the bar's reads.
        let mut screen = FakeBridgeHost::empty_device();
        screen.line = host.line.clone();
        let library = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let sync = library.sync();
        let sources = sync.sync_sources();
        let line = host.line.clone();
        let unanswered = UnansweredCount::default();
        let count = unanswered.clone();
        let asked = Rc::new(RefCell::new(Vec::new()));
        let heard = asked.clone();
        let toggles = asked.clone();
        let app = FakeApp::open(screen).await;
        let ui = app.cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            cx.new(|cx| UiStore::new(alert, cx))
        });
        let shown_ui = ui.clone();
        let opened = library.clone();
        let layers = LayerWindow::open_in(app, language, move |parts, window, cx| {
            let followed = follow_library(
                idle_sources(stopped_sources(), sources, &line),
                &line,
                &count,
                no_failure,
                |_, _| {},
                cx,
            );
            let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
            let reads = library.membership_reads();
            let members = cx.new(|cx| {
                let mut members = MembershipStore::new(
                    reads,
                    &count,
                    reporter.clone(),
                    |error| panic!("{error}"),
                    cx,
                );
                members.start(cx);
                members
            });
            let outputs = library.outputs();
            let pauses = QueuePauses::new(
                LibrarySessionHandle::sync(library.as_ref()),
                library.downloads(),
                cx.new(|_| Outputs::new(outputs, panicking_bug_reports())),
                count.clone(),
                |error, _| panic!("a pause was refused: {error}"),
            );
            let projection_strings = Rc::new(strings_in("en-US"));
            let projections = cx.new(|cx| {
                LibraryProjectionStore::new(
                    count.clone(),
                    projection_strings,
                    panicking_bug_reports(),
                    |error| panic!("{error}"),
                    cx,
                )
            });
            let images = ImageStore::new(
                Arc::new(FakeImages::new(line.clone())),
                cx.background_executor().clone(),
            );
            let asks = |asked: Asked| -> WindowAction {
                let heard = heard.clone();
                Rc::new(move |_, _| heard.borrow_mut().push(asked.clone()))
            };
            let handlers = PersonMenuHandlers {
                set_up_cloud_home: asks(Asked::SetUpCloudHome),
                add_device: asks(Asked::AddDevice),
                invite: Rc::new({
                    let heard = heard.clone();
                    move |location, _, _| heard.borrow_mut().push(Asked::Invite(location))
                }),
                settings: asks(Asked::Settings),
            };
            let person = PersonParts::new(
                members.read(cx).people().clone(),
                members.read(cx).self_is_admin().clone(),
                followed.stores.sync_status.clone(),
                images,
                handlers,
            );
            let zone = DeviceTimeZone::default();
            zone.set(Some(DesktopTimeZone::UTC));
            let look = StorageBarLook {
                strings: parts.strings,
                theme: parts.theme,
                report_bug: Rc::new(|bug| panic!("{bug}")),
            };
            let activity = ActivityParts {
                activity: followed.stores.sync_activity.clone(),
                subsonic: cx.new(|_| SubsonicStore::default()),
                launch: LaunchProblems::default(),
                library_load: cx.new(|_| None),
                read_names: Rc::new(|_, _| Task::ready(NetworkNames(Default::default()))),
                stack: parts.stack.clone(),
                navigation: cx.new(|_| SettingsNavigation::default()),
                open_settings: asks(Asked::Settings),
                open_storage_manager: Rc::new(|_, _| {}),
                look,
                time_zone: cx.new(|_| zone),
            };
            let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
            let bar = GpuiTitleBar::new(
                TitleBarParts::new(
                    shown_ui,
                    projections,
                    Rc::new(Library::new(library.clone(), reporter)),
                    parts.root.clone(),
                    activity,
                    pauses,
                    person,
                ),
                window,
                cx,
            );
            BarHost {
                bar,
                buttons: GpuiWindow::new(cx),
                stack: parts.stack,
                root: parts.root,
                followed,
                members,
                asked: toggles,
            }
        })
        .await;
        let mut layers = layers;
        // A person's window opens at this size, on a display with room for it.
        layers.component.input.resize(MainWindow::DEFAULT_SIZE);
        layers.component.app.also_await(move |_| unanswered.value());
        layers.component.app.settle().unwrap();
        Self { layers, host, sync, ui, library: opened, asked }
    }

    fn press(&mut self, id: &'static str) {
        self.layers.component.counted(WorkBudget::discrete(id), |window| window.click(id));
    }

    /// Core says the person has `role`.
    fn role(&mut self, role: BridgeMemberRole) {
        let library = &self.host.libraries[0];
        let budget = title_bar_push("Change the person's role");
        self.layers.component.counted(budget, |_| library.set_members(Ok(person(role))));
    }

    /// Core says whether the library has a cloud home, one recorded in Dropbox.
    fn cloud_home(&mut self, has_cloud_home: bool) {
        self.status("Change the cloud home", |status| {
            status.cloud_home = if has_cloud_home {
                BridgeCloudHome::Recorded { location: dropbox_location() }
            } else {
                BridgeCloudHome::Absent
            };
        });
    }

    /// Core says a setup of a cloud home runs, which has recorded no storage yet.
    fn setup_runs(&mut self) {
        self.status("Start a setup", |status| {
            status.cloud_home = BridgeCloudHome::SettingUp;
            status.setup_running = true;
        });
    }

    /// Core pushes the sync status after `change`, in `interaction`.
    fn status(
        &mut self,
        interaction: &'static str,
        change: impl FnOnce(&mut BridgeSyncStatusSnapshot),
    ) {
        let store = self.layers.view.clone();
        let mut snapshot = self.layers.component.app.cx.read(|cx| {
            let store = store.read(cx).followed.stores.sync_status.snapshot();
            store.read(cx).clone().expect("the status is read")
        });
        change(&mut snapshot);
        let sync = &self.sync;
        let budget = title_bar_push(interaction);
        self.layers.component.counted(budget, |_| sync.set_status(snapshot));
    }

    /// What assistive technology reads of the open menu's `line`.
    fn menu_line(&mut self, line: &str) -> serde_json::Value {
        self.layers.component.input.activate_accessibility();
        self.layers.component.app.settle().unwrap();
        self.layers.component.input.accessible_node("MenuItemRadio", line)
    }

    /// Core says bytes started to move.
    fn start_moving_bytes(&mut self) {
        let sync = &self.sync;
        self.layers.component.app.counted(activity_push("Start moving bytes"), |_| {
            sync.indicator.owe(Ok(BridgeSyncIndicator {
                ring: Some(BridgeActivityRing::Turns),
                held: false,
                metadata_waiting: false,
                failure: None,
                full_disk: None,
            }));
        });
    }

    fn painted(&mut self, words: &str) -> bool {
        self.layers.component.paints(words)
    }

    fn searches(&self) -> Vec<String> {
        self.host.line.arguments("subscribe_library_search.set_query")
    }

    fn type_letter(&mut self, letter: &'static str) {
        self.layers.component.input("Type in the search field", |window| window.type_text(letter));
        // The search waits for the typing to pause, and core then answers it.
        let app = &mut self.layers.component.app;
        app.cx.executor().advance_clock(Duration::from_millis(300));
        app.cx.run_until_parked();
        self.library.search().answer(letter, 1, BridgeSearchResults::default());
        app.settle().unwrap();
    }

    fn holds_the_keys(&mut self, host: impl FnOnce(&BarHost) -> FocusHandle + 'static) -> bool {
        let view = self.layers.view.clone();
        let focus = self.layers.component.app.cx.read(|cx| host(view.read(cx)));
        self.layers.component.input.visual.update(|window, _| focus.is_focused(window))
    }

    fn focus_search(&mut self) {
        self.layers
            .component
            .update("Focus the search field", |host, window, cx| host.bar.focus_search(window, cx));
    }

    fn finish(self) {
        let handle = self.layers.component.window;
        self.layers
            .component
            .app
            .cx
            .update(|cx| {
                handle.update(cx, |host, _, cx| {
                    drop(host.followed.stop(cx));
                    host.members.update(cx, |members, _| drop(members.stop()));
                })
            })
            .unwrap();
        self.layers.component.app.settle().unwrap();
        // The window's view ends with its window, which ends the bar's search.
        let LayerWindow { view, component } = self.layers;
        drop(view);
        component.finish();
    }
}

#[gpui::test]
async fn the_focus_action_puts_the_caret_in_the_field(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    assert!(bar.holds_the_keys(|host| host.root.clone()), "the field opens with focus");
    bar.focus_search();
    bar.type_letter("h");
    assert_eq!(bar.searches(), ["h"], "the typed words are searched for once");
    bar.finish();
}

#[gpui::test]
async fn escape_takes_the_focus_out_of_the_field(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.focus_search();
    bar.layers.component.input("Press Escape", |window| window.shortcut("escape"));
    assert!(bar.holds_the_keys(|host| host.root.clone()));
    bar.finish();
}

#[gpui::test]
async fn a_member_made_admin_gets_invite_in_their_menu(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.role(BridgeMemberRole::Member);
    bar.press("avatar-button");
    assert!(bar.painted("Add device…"));
    assert!(!bar.painted("Invite someone…"));
    bar.layers.component.input("Close the menu", |window| window.shortcut("escape"));

    bar.role(BridgeMemberRole::Admin);
    bar.press("avatar-button");
    assert!(bar.painted("Invite someone…"));
    bar.finish();
}

// The menu of a member of a library with a cloud home has Add device…, a divider, Playlists,
// History, a divider and Settings….

/// Presses the member's menu's `line` and expects the side pane on `tab`.
async fn opens_the_side_pane(line: &'static str, tab: SidePaneTab) {
    let mut bar = Bar::open().await;
    bar.cloud_home(true);
    bar.role(BridgeMemberRole::Member);
    bar.press("avatar-button");
    bar.press(line);
    let ui = bar.ui.clone();
    let shown = bar.layers.component.app.cx.read(|cx| ui.read(cx).side_pane());
    assert_eq!(shown, (true, tab));
    bar.finish();
}

#[gpui::test]
async fn playlists_opens_the_side_pane(_cx: &mut TestAppContext) {
    opens_the_side_pane("menu-line-2", SidePaneTab::Playlists).await;
}

#[gpui::test]
async fn history_opens_the_side_pane(_cx: &mut TestAppContext) {
    opens_the_side_pane("menu-line-3", SidePaneTab::History).await;
}

/// Presses the admin's menu's `line` and expects the window asked for `asked` alone.
async fn asks_the_window_for(line: &'static str, asked: Asked) {
    let mut bar = Bar::open().await;
    bar.cloud_home(true);
    bar.role(BridgeMemberRole::Admin);
    bar.press("avatar-button");
    bar.press(line);
    assert_eq!(*bar.asked.borrow(), [asked]);
    bar.finish();
}

#[gpui::test]
async fn add_device_asks_the_window_to_pair_one(_cx: &mut TestAppContext) {
    asks_the_window_for("menu-line-0", Asked::AddDevice).await;
}

#[gpui::test]
async fn invite_asks_the_window_to_invite(_cx: &mut TestAppContext) {
    asks_the_window_for("menu-line-1", Asked::Invite(dropbox_location())).await;
}

#[gpui::test]
async fn invite_waits_for_the_setups_storage(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.setup_runs();
    bar.role(BridgeMemberRole::Admin);
    bar.press("avatar-button");
    assert!(!bar.painted("Set up a cloud home…"));
    assert!(!takes_clicks(&bar.menu_line("Invite someone…")));
    bar.layers.component.input("Close the menu", |window| window.shortcut("escape"));
    assert!(!bar.painted("Add device…"));
    bar.finish();
}

#[gpui::test]
async fn settings_asks_the_window_for_its_settings(_cx: &mut TestAppContext) {
    // Settings… follows Invite someone…, Playlists, History and the two dividers.
    asks_the_window_for("menu-line-6", Asked::Settings).await;
}

#[gpui::test]
async fn set_up_a_cloud_home_asks_the_window_for_the_setup(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.cloud_home(false);
    bar.press("avatar-button");
    bar.press("menu-line-0");
    assert_eq!(*bar.asked.borrow(), [Asked::SetUpCloudHome]);
    bar.finish();
}

#[gpui::test]
async fn a_library_with_no_cloud_home_asks_for_one_first(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.cloud_home(false);
    bar.role(BridgeMemberRole::Admin);
    bar.press("avatar-button");
    // Add device…, after the setup's line.
    bar.press("menu-line-1");
    assert!(bar.asked.borrow().is_empty());
    assert!(bar.painted("Cancel"), "the question says the cloud home comes first");
    bar.finish();
}

/// How often each view of `View` rendered in `work`.
fn renders_of<View: 'static>(work: &HashMap<WindowId, WindowWork>) -> usize {
    let view = ViewWorkCounter::view_name::<View>();
    let instances = work.values().filter_map(|window| window.renders.get(view));
    instances.flat_map(|renders| renders.values()).sum()
}

#[gpui::test]
async fn a_change_of_activity_renders_the_button_alone(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    let sync = bar.sync.clone();
    let push = |bar: &mut Bar, label, ring, held| {
        bar.layers.component.app.counted(activity_push(label), |_| {
            sync.indicator.owe(Ok(BridgeSyncIndicator {
                ring,
                held,
                metadata_waiting: false,
                failure: None,
                full_disk: None,
            }));
        })
    };
    // The button that appears moves the search field, which leaves it room.
    let work = push(&mut bar, "Start moving bytes", Some(BridgeActivityRing::Turns), false);
    assert_eq!(renders_of::<GpuiActivityButton>(&work), 1);
    assert_eq!(renders_of::<GpuiSectionTabs>(&work), 0);
    assert_eq!(renders_of::<GpuiAvatarButton<FakeImages>>(&work), 0);

    let work = push(&mut bar, "Hold the queues", None, true);
    assert_eq!(renders_of::<GpuiActivityButton>(&work), 1);
    assert_eq!(renders_of::<GpuiSectionTabs>(&work), 0);
    assert_eq!(renders_of::<GpuiSearchField>(&work), 0);
    assert_eq!(renders_of::<GpuiAvatarButton<FakeImages>>(&work), 0);
    bar.finish();
}

#[gpui::test]
async fn a_change_of_the_persons_role_leaves_the_activity_button_as_drawn(
    _cx: &mut TestAppContext,
) {
    let mut bar = Bar::open().await;
    bar.start_moving_bytes();
    let library = &bar.host.libraries[0];
    let budget = title_bar_push("Change the person's role");
    let work = bar
        .layers
        .component
        .app
        .counted(budget, |_| library.set_members(Ok(person(BridgeMemberRole::Admin))));
    // The avatar, which reads the people, shows that the window drew.
    assert_eq!(renders_of::<GpuiAvatarButton<FakeImages>>(&work), 1);
    assert_eq!(renders_of::<GpuiActivityButton>(&work), 0);
    bar.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_the_bar_from_the_tabs_to_close(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    bar.start_moving_bytes();
    bar.layers.component.input.activate_accessibility();
    bar.layers.component.app.settle().unwrap();
    let read = bar.layers.component.input.read_aria();
    let controls = read
        .iter()
        .filter_map(|node| {
            let role = node["role"].as_str()?;
            if !matches!(role, "Tab" | "SearchInput" | "Button") {
                return None;
            }
            Some((role.to_owned(), node["label"].as_str()?.to_owned()))
        })
        .collect::<Vec<_>>();
    let control = |role: &str, label: &str| (role.to_owned(), label.to_owned());
    assert_eq!(
        controls,
        [
            control("Tab", "Library"),
            control("Tab", "Import"),
            control("SearchInput", "Search"),
            control("Button", "Activity"),
            control("Button", "Your menu"),
            control("Button", "Minimize"),
            control("Button", "Maximize"),
            control("Button", "Close"),
        ]
    );
    bar.finish();
}

/// The box around the elements of `role` that the bar paints.
fn painted_as(bar: &mut Bar, role: Role) -> Bounds<Pixels> {
    let painted = bar.layers.component.input.painted_elements();
    let of_role = painted.into_iter().filter(|(found, ..)| *found == role);
    of_role
        .map(|(.., bounds)| bounds)
        .reduce(|all, bounds| all.union(&bounds))
        .unwrap_or_else(|| panic!("the bar paints no {role:?}"))
}

/// The box of the control `id`.
fn control(bar: &mut Bar, id: &'static str) -> Bounds<Pixels> {
    let bounds = bar.layers.component.input.visual.debug_bounds(id);
    bounds.unwrap_or_else(|| panic!("the bar draws no {id}"))
}

/// Checks that the bar of a computer whose language is `language`, while bytes move, has its
/// parts in order from the side where the language starts: the tabs, the search field, the
/// controls and the caption buttons, with Close outermost.
async fn parts_stand_in_order(language: &'static str) {
    let mut bar = Bar::open_in(language).await;
    bar.start_moving_bytes();
    let width = bar.layers.component.input.visual.update(|window, _| window.viewport_size().width);
    let tabs = painted_as(&mut bar, Role::Tab);
    let field = painted_as(&mut bar, Role::Field);
    let [activity, avatar, minimize, zoom, close] =
        ["activity-button", "avatar-button", "window-minimize", "window-zoom", "window-close"]
            .map(|id| control(&mut bar, id));
    // How far a part starts and ends from the window's edge where the language starts.
    let from_start = |part: Bounds<Pixels>| match language {
        "he" => (width - part.right(), width - part.left()),
        _ => (part.left(), part.right()),
    };
    let parts = [tabs, field, activity, avatar, minimize, zoom, close].map(from_start);
    assert!(parts.windows(2).all(|pair| pair[0].1 <= pair[1].0), "{parts:?}");
    // The tabs' edges are rounded to whole pixels.
    assert!((tabs.center().x - width / 2.).abs() <= px(0.5), "{tabs:?} in {width:?}");
    assert_eq!(width - from_start(close).1, ThemeSpace::EDGE);
    assert_eq!(from_start(avatar).0 - from_start(activity).1, ThemeSpace::GROUP);
    assert_eq!(from_start(minimize).0 - from_start(avatar).1, ThemeSpace::SECTION);
    bar.finish();
}

#[gpui::test]
async fn the_title_bar_runs_from_the_left_in_english(_cx: &mut TestAppContext) {
    parts_stand_in_order("en-US").await;
}

#[gpui::test]
async fn the_title_bar_mirrors_in_hebrew(_cx: &mut TestAppContext) {
    parts_stand_in_order("he").await;
}

#[gpui::test]
async fn the_activity_button_leaves_the_fields_width(_cx: &mut TestAppContext) {
    let mut bar = Bar::open().await;
    // At its least width the main window has less room than the field asks for.
    let budget = WorkBudget::resize("Resize the window to its least width");
    bar.layers.component.counted(budget, |window| window.resize(MainWindow::MIN_SIZE));
    let before = painted_as(&mut bar, Role::Field).size.width;
    assert!(!bar.layers.component.shows("activity-button"));
    bar.start_moving_bytes();
    assert!(bar.layers.component.shows("activity-button"));
    assert_eq!(painted_as(&mut bar, Role::Field).size.width, before);
    bar.finish();
}

#[gpui::test]
async fn the_room_beside_the_search_field_drags_the_window_in_hebrew(_cx: &mut TestAppContext) {
    let mut bar = Bar::open_in("he").await;
    let tabs = painted_as(&mut bar, Role::Tab);
    let field = painted_as(&mut bar, Role::Field);
    let position = point((field.right() + tabs.left()) / 2., field.center().y);
    bar.layers.component.input("Double-click the room beside the search field", |window| {
        window.visual.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
    });
    assert_eq!(*bar.asked.borrow(), [Asked::Maximize(true)]);
    bar.finish();
}
