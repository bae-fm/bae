use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

use bae_gpui::{
    instance::{Edition, OpenRequest},
    open_window_with_host, player_root_with_host,
    updates::AppUpdates,
    FirstRequest, RootView, Updates,
};
use bae_gpui_app_test_support::{click, painted_elements, HarnessWindow, WindowStep};
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearancePreferences},
    fonts::{load_bundled_fonts, TEXT_FAMILY},
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, LocaleReadError, MessageBugs},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeScreen,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    shot_elements,
    view_work_counter::{ViewWorkCounter, WindowWork},
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeScannerCamera};
use bae_gpui_services::{
    settings_navigation::SettingsPage, user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_settings_window::{BuildStamp, ChoosePicture, GpuiSettingsWindow};
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, CapturedShot, ShotRenderer};
use bae_gpui_test_support::{HeldCommand, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AnyWindowHandle, App, AppContext, Bounds, Context, Decorations, Entity,
    HeadlessAppContext, InputEvent, IntoElement, Keystroke, Modifiers, MouseButton, MouseMoveEvent,
    ParentElement, Pixels, PlatformInput, Point, QuitMode, Render, ScrollDelta, ScrollEvent,
    Styled, Task, TestAppContext, TestDispatcher, Tiling, VisualTestContext, Window,
    WindowAppearance, WindowHandle, WindowId,
};
use gpui_renderer_wgpu::CosmicTextSystem;

use crate::devices_window::{DevicesLook, DevicesWindow, OpenDevices};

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

/// The reads and the pictures that the app of `window` has asked for and not been
/// answered.
fn unanswered(window: WindowHandle<RootView<FakeBridgeHost>>, cx: &App) -> usize {
    window.read(cx).map_or(0, |root| root.unanswered_reads() + root.unanswered_images())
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

/// A scene's window with, over part of it, the content of a second window, for one picture of
/// both.
struct TwoWindows {
    main: Entity<RootView<FakeBridgeHost>>,
    /// The second window's content and its place, while the picture has one.
    second: Option<(Entity<GpuiSettingsWindow>, Bounds<Pixels>)>,
}

impl Render for TwoWindows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let second = self.second.as_ref().map(|(content, place)| {
            div()
                .absolute()
                .left(place.origin.x)
                .top(place.origin.y)
                .w(place.size.width)
                .h(place.size.height)
                .child(content.clone())
        });
        shot_elements::shot_root(div().size_full().child(self.main.clone()).children(second), cx)
    }
}

/// What a person does on a scene's settled window before its picture.
pub struct SceneHands<'a> {
    cx: &'a mut HeadlessAppContext,
    window: WindowHandle<RootView<FakeBridgeHost>>,
    settling: &'a Settling,
    /// The computer's core, whose answers and steps the scene gives.
    pub host: &'a FakeBridgeHost,
    /// The held calls whose commands the picture shows running, released after it.
    running: Vec<String>,
    /// The window's content once a second window's was drawn over it.
    two_windows: Option<Entity<TwoWindows>>,
}

impl SceneHands<'_> {
    /// Clicks the first control or line that says `label`, and waits for the app to settle.
    pub fn press(&mut self, label: &str) -> gpui::Result<()> {
        self.press_nth(label, 0)
    }

    /// Clicks the `nth` control that says `label`, counting from the top of the paint order,
    /// and waits for the app to settle.
    pub fn press_nth(&mut self, label: &str, nth: usize) -> gpui::Result<()> {
        self.click(label, nth)?;
        self.settle()
    }

    /// Clicks `label` for a command whose `call` the fixture holds, and waits for the app to
    /// settle around it.
    pub fn press_holding(&mut self, label: &str, call: &str) -> gpui::Result<()> {
        self.click(label, 0)?;
        self.settle_holding(call)
    }

    /// Waits for the app to settle around the running command whose `call` the fixture holds.
    pub fn settle_holding(&mut self, call: &str) -> gpui::Result<()> {
        self.running.push(call.to_owned());
        let held = HeldCommand { call, work: RootView::<FakeBridgeHost>::SESSION_CHANGE_WORK };
        self.settle_with(Some(&held))
    }

    /// Clicks `position` of the window, for a control that says nothing, and waits for the app
    /// to settle.
    pub fn press_at(&mut self, position: Point<Pixels>) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            click_at(position, MouseButton::Left, window, cx);
        })?;
        self.settle()
    }

    /// Clicks the secondary button at `position`, as a person does to open the menu of what is
    /// there, and waits for the app to settle. The menu opens at the pointer.
    pub fn press_secondary_at(&mut self, position: Point<Pixels>) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            window.dispatch_event(moved_to(position).to_platform_input(), cx);
            click(position, MouseButton::Right, Modifiers::none(), 1, window, cx);
        })?;
        self.settle()
    }

    /// Rests the pointer on the first control or line that says `label`, which the picture
    /// draws as hovered, and waits for the app to settle.
    pub fn hover(&mut self, label: &str) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, 0, window, cx)?;
            window.dispatch_event(moved_to(position).to_platform_input(), cx);
            Ok::<_, std::io::Error>(())
        })??;
        self.settle()
    }

    /// Turns the wheel over the first control or line that says `label`, which scrolls what
    /// is under it `down` further, and waits for the app to settle.
    pub fn scroll(&mut self, label: &str, down: Pixels) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, 0, window, cx)?;
            let delta = ScrollDelta::Pixels(point(px(0.), -down));
            let wheel = ScrollEvent { position, delta, ..Default::default() };
            window.dispatch_event(PlatformInput::Scroll(wheel), cx);
            pointer_leaves(window, cx);
            Ok::<_, std::io::Error>(())
        })??;
        self.settle()
    }

    /// Lets `time` pass on the app's clock, as while a person waits, and waits for the app
    /// to settle.
    pub fn pass(&mut self, time: Duration) -> gpui::Result<()> {
        self.cx.background_executor().advance_clock(time);
        self.settle()
    }

    /// Types `text` into the focused field, as the keyboard does.
    pub fn type_text(&mut self, text: &str) -> gpui::Result<()> {
        for typed in text.chars() {
            self.cx.update_window(self.window.into(), |_, window, cx| {
                let os = cx.platform_info().os;
                let keystroke = Keystroke::parse_with_os(&typed.to_string(), os)
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
                window.dispatch_keystroke(keystroke, cx);
                Ok::<_, std::io::Error>(())
            })??;
        }
        self.settle()
    }

    pub fn settle(&mut self) -> gpui::Result<()> {
        self.settle_with(None)
    }

    /// Asks the window for the library `id`, as choosing it does, and waits for the app to
    /// settle.
    pub fn switch_library(&mut self, id: &str) -> gpui::Result<()> {
        self.window
            .update(self.cx, |root, _, cx| root.switch_library(id.into(), cx))?
            .map_err(std::io::Error::other)?;
        self.settle()
    }

    /// Makes the window the one the person works in, which its title bar shows, and waits
    /// for the app to settle.
    pub fn activate_window(&mut self) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, _| window.activate_window())?;
        self.settle()
    }

    /// Draws Settings on `page` over the window at `place`, as a Settings window over this
    /// one shows in a picture of both, and waits for the app to settle. The computer opens no
    /// second window.
    pub fn show_settings_over(
        &mut self,
        page: SettingsPage,
        place: Bounds<Pixels>,
    ) -> gpui::Result<()> {
        let two_windows = self.two_windows()?;
        let theme = self.cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::SCREEN.theme(), cx));
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let main = two_windows.read(cx).main.clone();
            let settings = main.update(cx, |main, cx| {
                main.select_settings_page(page, cx);
                main.settings_window(theme, window, cx).expect("a library is open")
            });
            two_windows.update(cx, |windows, cx| {
                windows.second = Some((settings, place));
                cx.notify();
            });
        })?;
        self.draw_and_settle()
    }

    /// Takes away what [`Self::show_settings_over`] drew, as closing that window does.
    pub fn close_settings_over(&mut self) -> gpui::Result<()> {
        let two_windows = self.two_windows()?;
        self.cx.update(|cx| {
            two_windows.update(cx, |windows, cx| {
                windows.second = None;
                cx.notify();
            })
        });
        self.draw_and_settle()
    }

    /// The window's content as [`TwoWindows`], which the first call makes it.
    fn two_windows(&mut self) -> gpui::Result<Entity<TwoWindows>> {
        if let Some(two_windows) = &self.two_windows {
            return Ok(two_windows.clone());
        }
        let main = self.window.entity(&*self.cx)?;
        let two_windows = self.cx.update_window(self.window.into(), |_, window, cx| {
            window.replace_root(cx, |_, _| TwoWindows { main, second: None })
        })?;
        self.two_windows = Some(two_windows.clone());
        Ok(two_windows)
    }

    /// Draws a frame, which asks for the pictures the window now shows, and waits for the app
    /// to settle.
    fn draw_and_settle(&mut self) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })?;
        self.settle()
    }

    fn show_startup_details(&mut self) -> gpui::Result<()> {
        let window = self.window;
        self.cx.update(|cx| window.update(cx, RootView::show_startup_details))??;
        self.settle()
    }

    fn settle_with(&mut self, held: Option<&HeldCommand<'_>>) -> gpui::Result<()> {
        let window = self.window;
        let two_windows = self.two_windows.clone();
        let unanswered = move |cx: &App| match &two_windows {
            None => unanswered(window, cx),
            // The window's content is no longer the app's view alone.
            Some(two_windows) => {
                let main = two_windows.read(cx).main.read(cx);
                main.unanswered_reads() + main.unanswered_images()
            }
        };
        self.settling.wait_for_shot(self.cx, held, unanswered).map_err(std::io::Error::other)?;
        Ok(())
    }

    fn click(&mut self, label: &str, nth: usize) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, nth, window, cx)?;
            click_at(position, MouseButton::Left, window, cx);
            Ok::<_, std::io::Error>(())
        })??;
        Ok(())
    }
}

fn moved_to(position: Point<Pixels>) -> MouseMoveEvent {
    MouseMoveEvent { position, ..Default::default() }
}

/// The middle of the `nth` control or line that says `label`, counting from the top of the
/// paint order.
fn center_of(
    label: &str,
    nth: usize,
    window: &mut Window,
    cx: &mut App,
) -> std::io::Result<Point<Pixels>> {
    let painted = painted_elements(window, cx);
    let found = painted.iter().filter(|(_, said, _)| said == label).nth(nth);
    let said = || painted.iter().map(|(_, said, _)| said).collect::<Vec<_>>();
    let (_, _, bounds) = found
        .ok_or_else(|| std::io::Error::other(format!("Nothing says {label}: {:?}", said())))?;
    Ok(bounds.center())
}

/// Moves the pointer to `position` and presses `button` there.
fn click_at(position: Point<Pixels>, button: MouseButton, window: &mut Window, cx: &mut App) {
    window.dispatch_event(moved_to(position).to_platform_input(), cx);
    click(position, button, Modifiers::none(), 1, window, cx);
    pointer_leaves(window, cx);
}

/// Moves the pointer out of the window, so that nothing under it draws as hovered.
fn pointer_leaves(window: &mut Window, cx: &mut App) {
    window.simulate_mouse_move(point(px(-1.), px(-1.)), cx);
}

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
        Self::open_over(host, language, settings, DEVELOPMENT_BUILD, FirstRequest::Discover, |_| {
            None
        })
        .await
    }

    /// [`Self::open_in`] as the build that `build` names.
    pub async fn open_built(
        host: FakeBridgeHost,
        language: &'static str,
        build: BuildStamp,
    ) -> Self {
        let settings = crate::settings_directory();
        Self::open_over(host, language, settings, build, FirstRequest::Discover, |_| None).await
    }

    /// [`Self::open`] in an app with the update check that `check` makes.
    pub async fn open_updating(
        host: FakeBridgeHost,
        check: impl FnOnce(&mut App) -> Entity<AppUpdates>,
    ) -> Self {
        let settings = crate::settings_directory();
        let first = FirstRequest::Discover;
        let updates = |cx: &mut App| Some(check(cx));
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, first, updates).await
    }

    /// [`Self::open`] as a `--dev-reset <profile>` launch opens.
    #[cfg(all(feature = "dev-reset", unix))]
    pub async fn open_dev_reset(host: FakeBridgeHost, profile: &str) -> Self {
        let first = FirstRequest::DevReset { profile: profile.into() };
        let settings = crate::settings_directory();
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, first, |_| None).await
    }

    /// [`Self::open`] on a computer whose preferences folder `prepare` has filled.
    pub async fn open_prepared(
        host: FakeBridgeHost,
        prepare: impl FnOnce(&std::path::Path),
    ) -> Self {
        let settings = crate::settings_directory();
        prepare(settings.path());
        Self::open_over(host, "en-US", settings, DEVELOPMENT_BUILD, FirstRequest::Discover, |_| {
            None
        })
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
        updates: impl FnOnce(&mut App) -> Updates,
    ) -> Self {
        let fonts = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
        load_bundled_fonts(fonts.as_ref()).expect("the test uses the shipped fonts");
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
        let opened = folders.clone();
        computer.open_folder = Rc::new(move |folder, _, _| {
            opened.borrow_mut().push(folder);
            Task::ready(Ok(()))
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
        let mut window = HarnessWindow::new(root.into(), &cx);
        window.set_viewport();
        Self {
            cx,
            window,
            root,
            host,
            screens,
            camera,
            folders,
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
        let look = BaeShotLook::SCREEN;
        let settings = crate::settings_directory();
        let sorts = BrowseSortPreferences::new(settings.path());
        let launch_problems = fixture.launch_problems.clone();
        let host = Arc::new(fixture);
        let app_host = host.clone();
        let restore = GpuiRestorePreference::open(settings.path());
        let root = cx.update(|cx| {
            cx.set_global(GpuiAppearancePreferences::open(settings.path()));
            player_root_with_host(
                cx,
                look.theme(),
                preferences,
                MessageBugs::new(|detail| panic!("{detail}")),
                app_host,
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
        let window = cx.open_window(board.viewport(), root)?;
        report_desktop(&mut cx, window.into(), look.scale);
        let unanswered = |cx: &App| unanswered(window, cx);
        let mut running = Vec::new();
        let result = (|| {
            settling
                .wait_for_shot(&mut cx, held.as_ref(), unanswered)
                .map_err(std::io::Error::other)?;
            let mut hands = SceneHands {
                cx: &mut cx,
                window,
                settling: &settling,
                host: &host,
                running: Vec::new(),
                two_windows: None,
            };
            let acted = act(&mut hands);
            running = hands.running;
            acted?;
            ShotRenderer::capture_settled(&mut cx, window.into(), name, board, look)
        })();
        cx.update_window(window.into(), |_, window, _| window.remove_window())?;
        for call in held_call.into_iter().chain(running.iter().map(String::as_str)) {
            line.release(call);
        }
        settling.wait_for_shot(&mut cx, None, unanswered).map_err(std::io::Error::other)?;
        line.close();
        result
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
            BaeShotLook::SCREEN.preferences(),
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
            renderer,
            name,
            board,
            host,
            preferences,
            |app, cx| {
                let theme = cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::SCREEN.theme(), cx));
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

    /// Draws the Storage Manager window over `fixture` after `steps`. A device with no
    /// open library draws the window that says so.
    pub fn capture_storage(
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        fixture: FakeBridgeHost,
        steps: &[WindowStep],
    ) -> gpui::Result<CapturedShot> {
        Self::capture_second_window(
            renderer,
            name,
            board,
            Arc::new(fixture),
            BaeShotLook::SCREEN.preferences(),
            |app, cx| {
                let theme = cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::SCREEN.theme(), cx));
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
            renderer,
            name,
            board,
            host,
            preferences,
            |_, cx| {
                let look = DevicesLook {
                    theme: BaeShotLook::SCREEN.theme(),
                    strings: BaeShotLook::SCREEN.strings(),
                };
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
        let look = BaeShotLook::SCREEN;
        let settings = crate::settings_directory();
        let sorts = BrowseSortPreferences::new(settings.path());
        let restore = GpuiRestorePreference::open(settings.path());
        let mut chosen = GpuiAppearancePreferences::open(settings.path());
        chosen.change(|appearance| *appearance = preferences)?;
        let root = cx.update(|cx| {
            cx.set_global(chosen);
            player_root_with_host(
                cx,
                look.theme(),
                move || Ok(look.locale()),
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
            report_desktop(&mut cx, main.into(), look.scale);
        }
        let app = cx.update(|cx| main.update(cx, |_, _, cx| cx.entity()))?;
        let (window, counted) = open(&app, &mut cx)?;
        let unanswered = move |cx: &App| reads(cx) + counted(cx);
        report_desktop(&mut cx, window.into(), look.scale);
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
                    report_desktop(&mut cx, main.into(), look.scale);
                    settling
                        .wait_for_shot(&mut cx, None, &unanswered)
                        .map_err(std::io::Error::other)?;
                    main.into()
                }
                DrawnWindow::Beside => window.into(),
            };
            ShotRenderer::capture_settled(&mut cx, drawn, name, board, look)
        })();
        cx.update(|cx| window.update(cx, |_, window, _| window.remove_window()))?;
        cx.update(|cx| main.update(cx, |_, window, _| window.remove_window()))?;
        settling.wait_for_shot(&mut cx, None, &unanswered).map_err(std::io::Error::other)?;
        line.close();
        result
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
    /// A test cannot answer the system's file picker, and [`RootView::show_settings`] takes no
    /// other one, so this window has no `CompanionRoot`: its caption does not close it.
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

    pub fn interaction(
        &mut self,
        budget: WorkBudget,
        input: impl FnOnce(&mut HarnessWindow),
    ) -> HashMap<WindowId, WindowWork> {
        self.counted(budget, |app| input(&mut app.window))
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
