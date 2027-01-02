use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bae_gpui::{
    instance::{Edition, OpenRequest},
    open_window_with_host, player_root_with_host,
    updates::AppUpdates,
    FirstRequest, RootView, Updates,
};
use bae_gpui_app_test_support::{HarnessWindow, WindowStep};
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearancePreferences},
    restore_preference::GpuiRestorePreference,
    strings::{DesktopTimeZone, LocalePreferences, LocaleReadError, MessageBugs},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeScreen,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::{ViewWorkCounter, WindowWork};
use bae_gpui_fake_core::{FakeBridgeHost, FakeFilePicker, FakeLibrary, FakeScannerCamera};
use bae_gpui_services::{
    file_manager::FileManagerError, settings_navigation::SettingsPage,
    user_defaults_codable::BrowseSortPreferences, windows_security::WindowsSecurityNotOpened,
};
use bae_gpui_settings_window::{BuildStamp, ChoosePicture, GpuiSettingsWindow};
use bae_gpui_shots_harness::{
    bundled_text_system, BaeShotLook, BoardSize, CapturedShot, ShotRenderer,
};
use bae_gpui_storage_cells::{StorageTableLayout, StorageTableLayoutFile};
use bae_gpui_test_support::{HeldCommand, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    AnyWindowHandle, App, AppContext, Context, Decorations, Entity, HeadlessAppContext, QuitMode,
    Render, Task, TestAppContext, TestDispatcher, Tiling, VisualTestContext, Window,
    WindowAppearance, WindowHandle, WindowId,
};

use crate::{
    devices_window::{DevicesLook, DevicesWindow, OpenDevices},
    scene_hands::SceneHands,
};

/// Counts what a component that a test draws itself has not answered.
type Awaited = Box<dyn Fn(&App) -> usize>;

/// The build that shots and tests say they run.
const DEVELOPMENT_BUILD: BuildStamp = BuildStamp { version: "0.0-dev", revision: None };

/// Which window a scene that opens one beside the main window draws.
#[derive(Clone, Copy)]
enum DrawnWindow {
    Main,
    Beside,
}

/// Tells `window` that it draws its own caption, at `scale`. The headless desktop does not
/// tell a window that resized itself its new size, and a report of its scale does.
fn report_desktop(cx: &mut HeadlessAppContext, window: AnyWindowHandle, scale: f32) {
    cx.simulate_window_decorations_change(
        window,
        Decorations::Client { tiling: Tiling::default() },
    );
    cx.simulate_window_scale_factor_change(window, scale);
}

/// Tells the window of `root` its new size each time the app has resized it, as a desktop
/// does. The headless one does not, and the app notifies `root` once it has resized.
fn report_resizes(cx: &mut App, root: WindowHandle<RootView<FakeBridgeHost>>) {
    let observed = root.update(cx, |_, window, cx| {
        let app = cx.entity();
        let report = |_, window: &mut Window, cx: &mut App| {
            if window.viewport_size() != window.bounds().size {
                window.bounds_changed(cx);
            }
        };
        window.observe(&app, cx, report).detach();
    });
    observed.expect("the main window is open");
}

/// The reads and the pictures that the app of `window` has asked for and not been
/// answered.
pub(crate) fn unanswered(window: WindowHandle<RootView<FakeBridgeHost>>, cx: &App) -> usize {
    window.read(cx).map_or(0, |root| root.unanswered_reads() + root.unanswered_images())
}

/// The shot that was `captured`, once its windows `closed` too. A capture that failed gives its
/// own error, with the error of a close that failed after it.
fn captured_then_closed(
    captured: gpui::Result<CapturedShot>,
    closed: gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    match (captured, closed) {
        (Ok(shot), Ok(())) => Ok(shot),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(closing)) => Err(std::io::Error::other(format!(
            "{error:#}. Closing the windows failed too: {closing:#}"
        ))
        .into()),
    }
}

/// A window that a scene opened beside the main one and draws.
pub struct SceneWindow<'a, V> {
    cx: &'a mut HeadlessAppContext,
    pub window: WindowHandle<V>,
    settling: &'a Settling,
    unanswered: &'a dyn Fn(&App) -> usize,
}

impl<V: Render> SceneWindow<'_, V> {
    /// Does `step` and waits for the window to settle.
    pub fn step(&mut self, step: WindowStep) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| step.perform(window, cx))?;
        self.settle()
    }

    /// Does `change` to the window and waits for it to settle.
    pub fn change(
        &mut self,
        change: impl FnOnce(&mut V, &mut Window, &mut Context<V>),
    ) -> gpui::Result<()> {
        self.window.update(self.cx, change)?;
        self.settle()
    }

    /// Waits for the answers the fake core owes.
    pub fn settle(&mut self) -> gpui::Result<()> {
        let unanswered = self.unanswered;
        self.settling.wait_for_shot(self.cx, None, unanswered).map_err(std::io::Error::other)?;
        Ok(())
    }
}

/// The zone of a fake computer whose test names none.
const UTC: DesktopTimeZone = DesktopTimeZone::UTC;

pub struct FakeApp {
    pub cx: TestAppContext,
    pub window: HarnessWindow,
    pub root: WindowHandle<RootView<FakeBridgeHost>>,
    pub host: Arc<FakeBridgeHost>,
    /// The screens the app reported to telemetry, in order.
    pub screens: Rc<RefCell<Vec<BridgeScreen>>>,
    /// The camera the app scans codes with.
    pub camera: FakeScannerCamera,
    /// The folders the app asked the file manager to open, in order.
    pub folders: Rc<RefCell<Vec<PathBuf>>>,
    /// What the file manager answers when the app asks it to open a folder.
    pub folder_answer: Rc<Cell<Result<(), FileManagerError>>>,
    /// How many times the app opened Windows Security.
    pub security_openings: Rc<Cell<usize>>,
    /// What Windows answers when the app opens Windows Security.
    pub security_answer: Rc<Cell<Result<(), WindowsSecurityNotOpened>>>,
    settling: Settling,
    counter: ViewWorkCounter,
    _settings: tempfile::TempDir,
    also_awaited: Vec<Awaited>,
}

impl FakeApp {
    /// The window draws an open library's main window, which its title bar's person button
    /// tells from the screens that can cover an open library.
    pub fn assert_library_shows(&mut self) {
        let button = self.window.visual.debug_bounds("avatar-button");
        assert!(button.is_some(), "the library shows");
    }

    pub async fn open(host: FakeBridgeHost) -> Self {
        Self::open_in(host, "en-US").await
    }

    /// [`Self::open`] on a computer whose language is `language`.
    pub async fn open_in(host: FakeBridgeHost, language: &'static str) -> Self {
        let settings = crate::settings_directory();
        Self::open_over(
            host,
            language,
            settings,
            DEVELOPMENT_BUILD,
            FirstRequest::Discover,
            UTC,
            |_| None,
        )
        .await
    }

    /// [`Self::open_in`] as the build that `build` names.
    pub async fn open_built(
        host: FakeBridgeHost,
        language: &'static str,
        build: BuildStamp,
    ) -> Self {
        let settings = crate::settings_directory();
        let first = FirstRequest::Discover;
        Self::open_over(host, language, settings, build, first, UTC, |_| None).await
    }

    /// [`Self::open`] on a computer in the time zone `zone`, where the other fakes are in UTC.
    pub async fn open_in_zone(host: FakeBridgeHost, zone: DesktopTimeZone) -> Self {
        let settings = crate::settings_directory();
        let first = FirstRequest::Discover;
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, first, zone, |_| None).await
    }

    /// [`Self::open`] in an app with the update check that `check` makes.
    pub async fn open_updating(
        host: FakeBridgeHost,
        check: impl FnOnce(&mut App) -> Entity<AppUpdates>,
    ) -> Self {
        let settings = crate::settings_directory();
        let first = FirstRequest::Discover;
        let updates = |cx: &mut App| Some(check(cx));
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, first, UTC, updates).await
    }

    /// [`Self::open`] as a `--dev-reset <profile>` launch opens.
    #[cfg(all(feature = "dev-reset", unix))]
    pub async fn open_dev_reset(host: FakeBridgeHost, profile: &str) -> Self {
        let first = FirstRequest::DevReset { profile: profile.into() };
        let settings = crate::settings_directory();
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, first, UTC, |_| None).await
    }

    /// [`Self::open`] on a computer whose preferences folder `prepare` has filled.
    pub async fn open_prepared(
        host: FakeBridgeHost,
        prepare: impl FnOnce(&std::path::Path),
    ) -> Self {
        let settings = crate::settings_directory();
        prepare(settings.path());
        Self::open_over(
            host,
            "en-US",
            settings,
            DEVELOPMENT_BUILD,
            FirstRequest::Discover,
            UTC,
            |_| None,
        )
        .await
    }

    /// The folder this computer keeps the app's preferences in.
    pub fn preferences_folder(&self) -> &std::path::Path {
        self._settings.path()
    }

    async fn open_over(
        host: FakeBridgeHost,
        language: &'static str,
        settings: tempfile::TempDir,
        build: BuildStamp,
        first: FirstRequest,
        zone: DesktopTimeZone,
        updates: impl FnOnce(&mut App) -> Updates,
    ) -> Self {
        let fonts = bundled_text_system().expect("the test uses the shipped fonts");
        let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, fonts);
        let host = Arc::new(host);
        let sorts = BrowseSortPreferences::new(settings.path());
        let restore = GpuiRestorePreference::open(settings.path());
        let screens = Rc::new(RefCell::new(Vec::new()));
        let reported = screens.clone();
        let report_screen = Rc::new(move |screen: BridgeScreen| reported.borrow_mut().push(screen));
        let camera = FakeScannerCamera::default();
        let folders = Rc::new(RefCell::new(Vec::new()));
        let mut computer = camera.computer();
        computer.time_zone = Rc::new(move |_| Task::ready(Ok(zone.clone())));
        let folder_answer = Rc::new(Cell::new(Ok(())));
        let (opened, answer) = (folders.clone(), folder_answer.clone());
        computer.open_folder = Rc::new(move |folder, _, _| {
            opened.borrow_mut().push(folder);
            Task::ready(answer.get())
        });
        let security_openings = Rc::new(Cell::new(0));
        let security_answer = Rc::new(Cell::new(Ok(())));
        let (openings, answer) = (security_openings.clone(), security_answer.clone());
        computer.open_windows_security = Rc::new(move |_, _| {
            openings.set(openings.get() + 1);
            Task::ready(answer.get())
        });
        let (counter, settling, opening) = cx.update(|cx| {
            cx.set_quit_mode(QuitMode::Explicit);
            cx.set_reduce_motion(true);
            cx.set_global(GpuiAppearancePreferences::open(settings.path()));
            let counter = ViewWorkCounter::install(cx);
            let settling = Settling::install(cx, host.line.clone());
            let updates = updates(cx);
            let theme = GpuiTheme::resolve(GpuiAppearance::default(), WindowAppearance::Light);
            let launch_problems = host.launch_problems.clone();
            let opening = open_window_with_host(
                cx,
                theme,
                move || {
                    Ok(LocalePreferences { languages: vec![language.into()], ..Default::default() })
                },
                MessageBugs::new(|detail| panic!("{detail}")),
                host.clone(),
                sorts,
                restore,
                report_screen,
                computer,
                build,
                first,
                updates,
                launch_problems,
            );
            (counter, settling, opening)
        });
        // Opening a test window queues its creation on this context's dispatcher.
        cx.run_until_parked();
        let root = opening.await.expect("the test window opened");
        cx.update(|cx| report_resizes(cx, root));
        let mut window = HarnessWindow::new(root.into(), &cx);
        window.scale(1.);
        Self {
            cx,
            window,
            root,
            host,
            screens,
            camera,
            folders,
            folder_answer,
            security_openings,
            security_answer,
            settling,
            counter,
            _settings: settings,
            also_awaited: Vec::new(),
        }
    }

    pub fn capture(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        held_call: Option<&str>,
        preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
        show_startup_details: bool,
    ) -> gpui::Result<CapturedShot> {
        Self::capture_after(renderer, name, board, fixture, held_call, preferences, |hands| {
            if show_startup_details {
                hands.show_startup_details()?;
            }
            Ok(())
        })
    }

    /// Draws the app over `fixture` after `act` did what a person would on its settled window.
    pub fn capture_after(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        held_call: Option<&str>,
        preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
        act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        let mut cx = renderer.context();
        let line = fixture.line.clone();
        let held = held_call.map(|call| {
            line.hold(call);
            HeldCommand { call, work: RootView::<FakeBridgeHost>::SESSION_CHANGE_WORK }
        });
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let settings = crate::settings_directory();
        let sorts = BrowseSortPreferences::new(settings.path());
        let launch_problems = fixture.launch_problems.clone();
        let host = Arc::new(fixture);
        let app_host = host.clone();
        let restore = GpuiRestorePreference::open(settings.path());
        let picker = FakeFilePicker::default();
        let mut computer = FakeScannerCamera::default().computer();
        computer.pick_path = picker.pick_path();
        let root = cx.update(|cx| {
            cx.set_global(GpuiAppearancePreferences::open(settings.path()));
            player_root_with_host(
                cx,
                BaeShotLook::theme(),
                preferences,
                MessageBugs::new(|detail| panic!("{detail}")),
                app_host,
                sorts,
                restore,
                Rc::new(|_| {}),
                computer,
                DEVELOPMENT_BUILD,
                FirstRequest::Discover,
                None,
                launch_problems,
            )
        });
        let window = cx.open_window(board.viewport(), root)?;
        report_desktop(&mut cx, window.into(), BaeShotLook::SCALE);
        let unanswered = |cx: &App| unanswered(window, cx);
        let mut running = Vec::new();
        let result = (|| {
            settling
                .wait_for_shot(&mut cx, held.as_ref(), unanswered)
                .map_err(std::io::Error::other)?;
            let mut hands = SceneHands::new(&mut cx, window, &settling, &host, picker);
            let acted = act(&mut hands);
            running = hands.into_running();
            acted?;
            ShotRenderer::capture_settled(&mut cx, window.into(), name, board)
        })();
        let closed = (|| {
            cx.update_window(window.into(), |_, window, _| window.remove_window())?;
            for call in held_call.into_iter().chain(running.iter().map(String::as_str)) {
                line.release(call);
            }
            settling.wait_for_shot(&mut cx, None, unanswered).map_err(std::io::Error::other)?;
            Ok(())
        })();
        line.close();
        captured_then_closed(result, closed)
    }

    /// Draws the Settings window of `fixture`'s open library after `steps`, which
    /// start on the pane the window opens on, with the appearance `preferences`
    /// chosen on this computer.
    pub fn capture_settings(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        preferences: GpuiAppearance,
        steps: &[WindowStep],
    ) -> gpui::Result<CapturedShot> {
        let host = Arc::new(fixture);
        Self::capture_settings_after(renderer, name, board, host, preferences, |scene| {
            steps.iter().try_for_each(|step| scene.step(*step))
        })
    }

    /// [`Self::capture_settings`] over `host` after `act` did what a person or core would.
    pub fn capture_settings_after(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        host: Arc<FakeBridgeHost>,
        preferences: GpuiAppearance,
        act: impl FnOnce(&mut SceneWindow<'_, GpuiSettingsWindow>) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        Self::capture_with_settings(
            renderer,
            name,
            board,
            host,
            preferences,
            DrawnWindow::Beside,
            act,
        )
    }

    /// Draws the main window of `fixture`'s computer after `steps` on the Settings window of
    /// its open library.
    pub fn capture_main_after_settings(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        steps: &[WindowStep],
    ) -> gpui::Result<CapturedShot> {
        Self::capture_with_settings(
            renderer,
            name,
            board,
            Arc::new(fixture),
            BaeShotLook::preferences(),
            DrawnWindow::Main,
            |scene| steps.iter().try_for_each(|step| scene.step(*step)),
        )
    }

    /// Opens the Settings window of `host`'s open library, does `act` on it, and draws
    /// `drawn`.
    fn capture_with_settings(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        host: Arc<FakeBridgeHost>,
        preferences: GpuiAppearance,
        drawn: DrawnWindow,
        act: impl FnOnce(&mut SceneWindow<'_, GpuiSettingsWindow>) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        Self::capture_second_window(
            crate::settings_directory().path(),
            renderer,
            name,
            board,
            host,
            preferences,
            |app, cx| {
                let theme = cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::theme(), cx));
                let window = cx.open_window(board.viewport(), |window, cx| {
                    app.update(cx, |app, cx| app.settings_window(theme, window, cx))
                        .expect("a library is open")
                })?;
                Ok((window, |_: &App| 0))
            },
            act,
            drawn,
        )
    }

    /// Draws the Storage Manager window over `fixture` after `steps`, on a computer that
    /// keeps `columns` as the table's layout. A device with no open library draws the window
    /// that says so.
    pub fn capture_storage(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        columns: &StorageTableLayout,
        steps: &[WindowStep],
    ) -> gpui::Result<CapturedShot> {
        let settings = crate::settings_directory();
        StorageTableLayoutFile::new(settings.path()).write(columns)?;
        Self::capture_second_window(
            settings.path(),
            renderer,
            name,
            board,
            Arc::new(fixture),
            BaeShotLook::preferences(),
            |app, cx| {
                let theme = cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::theme(), cx));
                let window = cx.open_window(board.viewport(), |window, cx| {
                    app.update(cx, |app, cx| {
                        app.storage_window(theme, Rc::new(|_, _| {}), window, cx)
                    })
                })?;
                Ok((window, |_: &App| 0))
            },
            |scene| steps.iter().try_for_each(|step| scene.step(*step)),
            DrawnWindow::Beside,
        )
    }

    /// Draws Your devices of `library` in a Settings window, after `act` did what a person or core
    /// would on it.
    pub fn capture_devices(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        library: FakeLibrary,
        preferences: GpuiAppearance,
        act: impl FnOnce(&mut SceneWindow<'_, DevicesWindow>, &OpenDevices) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        let host = Arc::new(FakeBridgeHost::empty_device());
        let open = OpenDevices::open(&host, library);
        let session = open.handle.clone();
        let unanswered = UnansweredCount::default();
        let awaited = unanswered.clone();
        Self::capture_second_window(
            crate::settings_directory().path(),
            renderer,
            name,
            board,
            host,
            preferences,
            |_, cx| {
                let look =
                    DevicesLook { theme: BaeShotLook::theme(), strings: BaeShotLook::strings() };
                let window = cx.open_window(board.viewport(), |window, cx| {
                    cx.new(|cx| DevicesWindow::new(session, unanswered, look, window, cx))
                })?;
                Ok((window, move |_: &App| awaited.value()))
            },
            |scene| act(scene, &open),
            DrawnWindow::Beside,
        )
    }

    /// Opens with `open` a window beside the main one of `host`'s computer, does `act` on it,
    /// and draws `drawn`. `open` also counts what its window has asked and not been answered.
    fn capture_second_window<V, U>(
        settings: &Path,
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        host: Arc<FakeBridgeHost>,
        preferences: GpuiAppearance,
        open: impl FnOnce(
            &Entity<RootView<FakeBridgeHost>>,
            &mut HeadlessAppContext,
        ) -> gpui::Result<(WindowHandle<V>, U)>,
        act: impl FnOnce(&mut SceneWindow<'_, V>) -> gpui::Result<()>,
        drawn: DrawnWindow,
    ) -> gpui::Result<CapturedShot>
    where
        V: Render + 'static,
        U: Fn(&App) -> usize,
    {
        let mut cx = renderer.context();
        let line = host.line.clone();
        let launch_problems = host.launch_problems.clone();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let sorts = BrowseSortPreferences::new(settings);
        let restore = GpuiRestorePreference::open(settings);
        let mut chosen = GpuiAppearancePreferences::open(settings);
        chosen.change(|appearance| *appearance = preferences)?;
        let root = cx.update(|cx| {
            cx.set_global(chosen);
            player_root_with_host(
                cx,
                BaeShotLook::theme(),
                move || Ok(BaeShotLook::locale()),
                MessageBugs::new(|detail| panic!("{detail}")),
                host,
                sorts,
                restore,
                Rc::new(|_| {}),
                FakeScannerCamera::default().computer(),
                DEVELOPMENT_BUILD,
                FirstRequest::Discover,
                None,
                launch_problems,
            )
        });
        let main = cx.open_window(board.viewport(), root)?;
        let reads = |cx: &App| unanswered(main, cx);
        settling.wait_for_shot(&mut cx, None, reads).map_err(std::io::Error::other)?;
        // A main window that the picture is of reads the size that the open library gave it.
        if matches!(drawn, DrawnWindow::Main) {
            report_desktop(&mut cx, main.into(), BaeShotLook::SCALE);
        }
        let app = cx.update(|cx| main.update(cx, |_, _, cx| cx.entity()))?;
        let (window, counted) = open(&app, &mut cx)?;
        let unanswered = move |cx: &App| reads(cx) + counted(cx);
        report_desktop(&mut cx, window.into(), BaeShotLook::SCALE);
        let result = (|| {
            settling.wait_for_shot(&mut cx, None, &unanswered).map_err(std::io::Error::other)?;
            // A window's first frame asks for the pictures it shows.
            cx.update_window(window.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            settling.wait_for_shot(&mut cx, None, &unanswered).map_err(std::io::Error::other)?;
            act(&mut SceneWindow {
                cx: &mut cx,
                window,
                settling: &settling,
                unanswered: &unanswered,
            })?;
            let drawn = match drawn {
                DrawnWindow::Main => {
                    // The main window reads the size that its screen after `act` gave it.
                    report_desktop(&mut cx, main.into(), BaeShotLook::SCALE);
                    settling
                        .wait_for_shot(&mut cx, None, &unanswered)
                        .map_err(std::io::Error::other)?;
                    main.into()
                }
                DrawnWindow::Beside => window.into(),
            };
            ShotRenderer::capture_settled(&mut cx, drawn, name, board)
        })();
        let closed = (|| {
            cx.update(|cx| window.update(cx, |_, window, _| window.remove_window()))?;
            cx.update(|cx| main.update(cx, |_, window, _| window.remove_window()))?;
            settling.wait_for_shot(&mut cx, None, &unanswered).map_err(std::io::Error::other)?;
            Ok(())
        })();
        line.close();
        captured_then_closed(result, closed)
    }

    /// Selects the Settings window's `page` from outside it, as the Storage
    /// Manager's Edit formats does.
    pub fn select_settings_page(&mut self, page: SettingsPage) {
        self.root
            .update(&mut self.cx, |root, _, cx| root.select_settings_page(page, cx))
            .expect("the test window is open");
    }

    /// Opens the content of the open library's Settings window, whose *Choose…* asks
    /// `choose_picture`, over this computer's appearance preferences, kept in `edition_config`.
    /// A test holds that answer open and answers it with a picture or a failure, which the fake
    /// computer's file picker doesn't do. [`RootView::show_settings`] takes no `ChoosePicture`,
    /// so this window has no `CompanionRoot`: its caption does not close it.
    pub async fn open_settings_choosing(
        &mut self,
        edition_config: &std::path::Path,
        choose_picture: ChoosePicture,
    ) -> HarnessWindow {
        let preferences = GpuiAppearancePreferences::open(edition_config);
        self.cx.update(|cx| {
            cx.set_global(preferences);
        });
        let app = self.root.entity(&self.cx).expect("the test window is open");
        let opening = self.cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| {
                let theme = GpuiWindowTheme::observe(window, cx);
                app.update(cx, |app, cx| {
                    app.settings_window_choosing(theme, choose_picture, window, cx)
                })
                .expect("a library is open")
            })
        });
        self.cx.run_until_parked();
        let root = opening.await.expect("the Settings window opened");
        // The window draws its own caption, as on a desktop with client decorations.
        self.cx.simulate_window_decorations_change(
            root.into(),
            Decorations::Client { tiling: Tiling::default() },
        );
        let mut window = HarnessWindow::new(root.into(), &self.cx);
        window.resize(GpuiSettingsWindow::content_size());
        window.scale(1.);
        self.settle().expect("the Settings window opens settled");
        window
    }

    /// The companion window that `show` opens, which draws its own caption.
    pub fn open_companion(
        &mut self,
        show: fn(&mut RootView<FakeBridgeHost>, &mut Context<RootView<FakeBridgeHost>>),
    ) -> HarnessWindow {
        let before = self.cx.windows();
        self.root.update(&mut self.cx, |root, _, cx| show(root, cx)).expect("the window is open");
        self.settle().expect("the companion window opens settled");
        let mut opened = self.cx.windows();
        opened.retain(|window| !before.contains(window));
        assert_eq!(opened.len(), 1, "one window opens");
        let window = opened[0];
        self.cx.simulate_window_decorations_change(
            window,
            Decorations::Client { tiling: Tiling::default() },
        );
        let mut window = HarnessWindow::new(window, &self.cx);
        window.scale(1.);
        self.settle().expect("the companion window draws its caption");
        window
    }

    /// Hand the window a launch's open request, as the running player does.
    pub fn receive_open(&mut self, request: OpenRequest) {
        self.root
            .update(&mut self.cx, |root, _, cx| root.receive_open(request, Edition::Bae, cx))
            .expect("the test window is open");
    }

    /// The detail of the error the window's alert shows.
    pub fn shown_error_detail(&self) -> Option<String> {
        let window = self.root.window_id();
        self.cx.update(|cx| {
            let root = self.root.read(cx).expect("the test window is open");
            root.shown_error(window, cx).and_then(|error| error.detail.clone())
        })
    }

    pub fn switch_library(&mut self, id: &str) {
        self.root
            .update(&mut self.cx, |root, _, cx| root.switch_library(id.into(), cx))
            .expect("the test window is open")
            .expect("the library host has started");
    }

    /// Waits until the app has its reads and its pictures and has drawn them.
    pub fn settle(&self) -> Result<(), String> {
        self.settling.wait(&self.cx, |cx| self.all_unanswered(cx))
    }

    /// Hands on each answer that the fake core owes and no test holds, for a look at the window
    /// while a held call runs.
    pub fn hand_on_answers(&self) {
        self.host.line.drawn_at_each_answer(|| self.cx.run_until_parked());
    }

    /// [`Self::settle`], with each frame `interval` after the one before.
    pub fn settle_frames(&self, interval: Duration) -> Result<(), String> {
        self.settling.wait_with_frame_interval(&self.cx, interval, |cx| self.all_unanswered(cx))
    }

    /// The app's unanswered reads and pictures, and what [`Self::also_await`] counts.
    fn all_unanswered(&self, cx: &App) -> usize {
        let added: usize = self.also_awaited.iter().map(|count| count(cx)).sum();
        unanswered(self.root, cx) + added
    }

    /// Make [`Self::settle`] wait for `unanswered` too.
    pub fn also_await(&mut self, unanswered: impl Fn(&App) -> usize + 'static) {
        self.also_awaited.push(Box::new(unanswered));
    }

    pub fn interaction(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        self.counted(budget, |app| input(&mut app.window));
    }

    /// [`Self::interaction`] for what reaches the app from outside its window,
    /// such as a launch's open request.
    pub fn counted(
        &mut self,
        budget: WorkBudget,
        action: impl FnOnce(&mut Self),
    ) -> HashMap<WindowId, WindowWork> {
        self.settle().expect("the interaction starts settled");
        self.counter.take();
        action(self);
        self.settle().expect("the interaction finishes settled");
        let counts = self.counter.take();
        budget.check(&counts).unwrap_or_else(|error| panic!("{error}"));
        counts
    }

    /// The draws and renders since they were last counted, for a budget that
    /// depends on what an interaction did.
    pub fn take_work(&mut self) -> HashMap<WindowId, WindowWork> {
        self.counter.take()
    }

    /// Closes each window beside the main one. The Settings window has no question to ask
    /// before it closes.
    pub fn close_windows_beside_the_main_one(&mut self) {
        let main = self.root.window_id();
        for window in self.cx.windows() {
            if window.window_id() != main {
                let closed = window.update(&mut self.cx, |_, window, _| window.remove_window());
                closed.expect("the window is open");
            }
        }
    }

    pub fn finish(self) {
        for handle in self.cx.windows().into_iter().rev() {
            let mut window = VisualTestContext::from_window(handle, &self.cx);
            if window.simulate_close() {
                window.update(|window, _| window.remove_window());
            }
            self.settle().expect("the app closes the test window's session");
        }
        assert!(self.cx.windows().is_empty());
        assert_eq!(self.host.line.snapshot(), Default::default());
        self.host.line.check_for_failure().unwrap();
    }
}

impl Drop for FakeApp {
    fn drop(&mut self) {
        self.host.line.close();
        self.cx.executor().run_until_parked();
    }
}
