//! bae's Windows and Linux app, drawn with GPUI.

mod activity;
mod activity_button;
mod app_screen;
mod app_service;
mod application_services;
mod avatar_button;
mod companion_root;
pub mod diagnostics;
pub mod environment_directory;
mod gpui_main_window;
pub mod instance;
mod launch_notice;
mod launch_window;
mod library_avatar_menu;
mod library_commands;
mod library_lifecycle;
mod library_shutdown_coordinator;
mod main_window;
mod main_window_layout;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod media_session;
mod menu_bar;
mod menu_command;
mod menu_handlers;
mod open_library_menu;
pub mod private_directory;
mod release_stamps;
mod restore_choice;
mod search_card;
mod section_tabs;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod session_unlock;
mod startup_failure;
mod title_bar;
mod transfer_line;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod updates;
mod window_frame;
mod window_titles;
#[cfg(windows)]
mod windows_handle;
#[cfg(windows)]
mod windows_security;

pub use activity::{activity_problems, ActivityParts, GpuiActivity};
pub use activity_button::GpuiActivityButton;
pub use app_service::storage_list_failed;
pub use application_services::ApplicationServices;
pub use avatar_button::{GpuiAvatarButton, InviteAction, PersonMenuHandlers, PersonParts};
pub use bae_gpui_settings_window::BuildStamp;
pub use launch_notice::show_launch_error;
#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub use launch_notice::{launch_notice_for_shot, ShotLaunchFailure};
pub use launch_window::run;
pub use library_avatar_menu::GpuiLibraryAvatarMenu;
pub use library_lifecycle::{FirstRequest, QuitChange, SwitchLibraryError};
pub use main_window::{MainWindow, MainWindowLimits, WelcomeWindow};
pub use main_window_layout::{GpuiMainWindowLayout, MainWindowLayoutState, MainWindowSection};
pub use menu_bar::{CommandState, GpuiMenuBar, GpuiMenuBarContainer};
pub use menu_command::{EditCommand, MenuCommand};
pub use menu_handlers::MenuHandlers;
pub use search_card::{search_card_face, search_card_no_matches, search_card_results};
pub use section_tabs::GpuiSectionTabs;
pub use title_bar::{GpuiTitleBar, TitleBarParts};
pub use transfer_line::{GpuiTransferLine, TransferLineKind, TransferQueueLine};
pub use window_frame::{
    CompanionPlacement, CompanionWindow, WindowFrameAutosave, WindowPlacementError,
};
pub use window_titles::set_window_title;

#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_bae_kit::BridgeScreen;
use std::{borrow::Cow, io};
#[cfg(any(test, feature = "test-utils"))]
use std::{rc::Rc, sync::Arc};

use app_screen::{AppScreen, LoadingWork};
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeHost, CauseChain,
};
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_bae_kit_services::LaunchProblems;
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow, SetWindowMaximized},
    GpuiSpinner, Presentations,
};
use bae_gpui_components::{ErrorAlert, GpuiWindow, WindowFrame};
#[cfg(any(test, feature = "test-utils"))]
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, artwork::GpuiArtworkAnalyzer,
    desktop_services::DesktopServices, file_panels::FilePanels,
};
use bae_gpui_welcome_screen::{welcome_element, GpuiWelcome, GpuiWelcomeWindow, ResetPrompt};
use companion_root::CompanionSlot;
use gpui::{
    div, App, AppContext, Context, Entity, EventEmitter, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Styled, Subscription, Task, Window, WindowHandle,
};
use library_lifecycle::{LibraryChanged, LibraryLifecycle, PendingOpen};
use startup_failure::StartupFailure;

const WINDOW_TITLE: &str = "bae";

/// The app's one update check, which a development build has none of.
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub type Updates = Option<Entity<updates::AppUpdates>>;
/// bae publishes no update of this app for this system.
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub type Updates = Option<std::convert::Infallible>;

/// The opening window observes the app's strings and the window's theme.
pub struct RootView<H: LibraryBootstrapHost<Handle: DesktopServices> = BridgeHost> {
    focus: FocusHandle,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    reporter: diagnostics::Reporter,
    screen: AppScreen,
    /// The welcome screen, while the home shows with no library open.
    welcome: Option<(Entity<GpuiWelcome<H>>, Subscription)>,
    /// The menu bar of the screens that show no library, once the library host has started.
    setup_bar: Option<Entity<menu_bar::GpuiMenuBarContainer<H::Handle>>>,
    /// The sheet over the open library's window that adds a library.
    add_library: Option<library_lifecycle::AddLibrarySheet<H>>,
    lifecycle: LibraryLifecycle<H>,
    retry_focus: FocusHandle,
    _theme_observer: Subscription,
    _decoration_observer: Subscription,
    frame: GpuiWindow,
    _wake_observer: Subscription,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    _unlock_listener: Option<Task<()>>,
    file_panels: FilePanels,
    artwork_analyzer: GpuiArtworkAnalyzer,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    media: Option<media_session::OpenMediaSession<H::Handle>>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    updates: Updates,
    window: gpui::AnyWindowHandle,
    /// The size limits the window has, none until a library or a setup screen opens.
    limits: Option<MainWindowLimits>,
    /// Open requests that wait for the library that is opening.
    opens: Vec<PendingOpen>,
    /// The app's error alert, which each library's `UiStore` writes.
    alert: Entity<AppErrorAlert>,
    presentations: Entity<Presentations>,
    /// The bundled fonts loaded, so windows draw with them.
    bundled_fonts: bool,
    settings_companion: Option<CompanionSlot<H>>,
    storage_companion: Option<CompanionSlot<H>>,
    /// Reads the library's name for *Rename library…*, which then opens its sheet.
    rename_read: Task<()>,
    _error_alert: Entity<ErrorAlert>,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub fn show_startup_details(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Result<()> {
        let AppScreen::StartupFailure(view) = &self.screen else {
            return Err(io::Error::other("The player did not show the startup notice").into());
        };
        let open = view
            .read(cx)
            .details(cx)
            .ok_or_else(|| io::Error::other("The startup notice has no causes"))?;
        open(window, cx);
        Ok(())
    }

    fn finding_libraries_line(&self, cx: &App) -> Cow<'static, str> {
        text!(self.strings.read(cx), Localizable, "Finding your libraries…")
    }
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> EventEmitter<QuitChange> for RootView<H> {}
impl<H: LibraryBootstrapHost<Handle: DesktopServices>> EventEmitter<LibraryChanged>
    for RootView<H>
{
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> Render for RootView<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let content = match &self.screen {
            AppScreen::Loading(work) => match work.view() {
                Some(view) => view.clone().into_any_element(),
                None => div()
                    .p(ThemeSpace::EDGE)
                    .child(GpuiSpinner::new(self.finding_libraries_line(cx), theme))
                    .into_any_element(),
            },
            AppScreen::StartupFailure(failure) => failure.clone().into_any_element(),
            AppScreen::Home => match (self.main_window(), &self.welcome) {
                (Some(main), _) => main.view.clone().into_any_element(),
                (None, Some((welcome, _))) => welcome_element(welcome, cx),
                // Before the library host runs, and until the open library's window is made,
                // there is nothing to show.
                (None, None) => div().into_any_element(),
            },
            AppScreen::KeychainLocked { .. } => app_screen::keychain_locked(self, theme, cx),
            AppScreen::ResetRequired { library_id, cause } => {
                app_screen::reset(self, library_id, ResetPrompt::Offered(*cause), theme, cx)
            }
            AppScreen::ResetUnfinished { library_id } => {
                app_screen::reset(self, library_id, ResetPrompt::Unfinished, theme, cx)
            }
            AppScreen::RestoreRequired { .. } | AppScreen::RestoreUnfinished { .. } => {
                let (welcome, _) =
                    self.welcome.as_ref().expect("a restore shows the welcome screen");
                welcome_element(welcome, cx)
            }
        };
        let mut frame = WindowFrame::for_window(window);
        let fixed = matches!(self.limits, Some(MainWindowLimits::Fixed(_)));
        if let WindowFrame::Client { resizable, .. } = &mut frame {
            *resizable &= !fixed;
        }
        let main = match &self.screen {
            AppScreen::Home => self.main_window(),
            _ => None,
        };
        let setup_bar = self.setup_bar.clone().filter(|_| self.shows_setup_bar());
        // The main window's title bar has the window's buttons.
        let frame = match &main {
            Some(_) => self.frame.bare_frame(frame, div().size_full().child(content), theme),
            None => GpuiWelcomeWindow {
                chrome: &self.frame,
                frame,
                menu_bar: setup_bar.as_ref().map(GpuiMenuBarContainer::cached),
                content,
            }
            .element(theme, self.strings.read(cx), cx),
        };
        // Drawn last, so that an alert covers the screen.
        let frame = frame.child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus)
            .on_action(move |action: &SetWindowMaximized, window, cx| {
                if !fixed {
                    window_frame::set_maximized(window, action.maximized, cx);
                }
            })
            .on_action(
                cx.listener(|view, _: &CloseWindow, window, cx| view.close_main_window(window, cx)),
            );
        // The menu bar's keys reach the window's root.
        let root = match main {
            Some(main) => (main.menu_keys)(root, window),
            None => match setup_bar {
                Some(bar) => GpuiMenuBarContainer::listen(&bar, root, window),
                None => root,
            },
        };
        let root = bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::root(root, cx);
        bae_gpui_bae_kit_views::shot_elements::shot_root(root, cx)
    }
}

/// Opens the player window and starts its library host, over which it does `first`.
pub fn open_window(
    cx: &mut App,
    fonts: io::Result<()>,
    reporter: diagnostics::Reporter,
    services: ApplicationServices,
    alert: Entity<AppErrorAlert>,
    first: FirstRequest,
    updates: Updates,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let bugs = reporter.message_bugs();
    open_themed_window(
        cx,
        system_locale_preferences,
        bugs,
        reporter,
        fonts,
        alert,
        updates,
        GpuiWindowTheme::observe,
        move |root, window, cx| {
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            {
                root.media = Some(media_session::open);
                root._unlock_listener = Some(session_unlock::listen(window, cx));
            }
            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            let _ = window;
            root.start(services, first, cx);
        },
    )
}

/// Opens the window after taking its first locale snapshot from the test's own
/// preference source.
#[cfg(test)]
fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let alert = cx.new(AppErrorAlert::new);
    open_themed_window(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        alert,
        None,
        GpuiWindowTheme::observe,
        |_, _, _| {},
    )
}

/// Opens a window in the theme that a test supplies.
#[cfg(test)]
fn open_fixed_window(
    theme: GpuiTheme,
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let alert = cx.new(AppErrorAlert::new);
    open_themed_window(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        alert,
        None,
        move |_, cx| GpuiWindowTheme::fixed(theme, cx),
        |_, _, _| {},
    )
}

/// Opens the player over a supplied host and appearance.
#[cfg(any(test, feature = "test-utils"))]
pub fn open_window_with_host<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    cx: &mut App,
    theme: GpuiTheme,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    host: Arc<H>,
    sorts: bae_gpui_services::user_defaults_codable::BrowseSortPreferences,
    restore: bae_gpui_bae_kit::restore_preference::GpuiRestorePreference,
    report_screen: Rc<dyn Fn(BridgeScreen)>,
    computer: ThisComputer,
    build: BuildStamp,
    first: FirstRequest,
    updates: Updates,
    problems: LaunchProblems,
) -> Task<gpui::Result<WindowHandle<RootView<H>>>> {
    let root = player_root_with_host(
        cx,
        theme,
        preferences,
        bugs,
        host,
        sorts,
        restore,
        report_screen,
        computer,
        build,
        first,
        updates,
        problems,
    );
    main_window::open(cx, root)
}

fn open_themed_window<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    reporter: diagnostics::Reporter,
    fonts: io::Result<()>,
    alert: Entity<AppErrorAlert>,
    updates: Updates,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
    start: impl FnOnce(&mut RootView<H>, &mut Window, &mut Context<RootView<H>>) + 'static,
) -> Task<gpui::Result<WindowHandle<RootView<H>>>> {
    let root =
        window_root(cx, preferences, bugs, reporter, fonts, alert, updates, window_theme, start);
    main_window::open(cx, root)
}

#[cfg(any(test, feature = "test-utils"))]
pub fn player_root_with_host<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    cx: &mut App,
    theme: GpuiTheme,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    host: Arc<H>,
    sorts: bae_gpui_services::user_defaults_codable::BrowseSortPreferences,
    restore: bae_gpui_bae_kit::restore_preference::GpuiRestorePreference,
    report_screen: Rc<dyn Fn(BridgeScreen)>,
    computer: ThisComputer,
    build: BuildStamp,
    first: FirstRequest,
    updates: Updates,
    problems: LaunchProblems,
) -> impl FnOnce(&mut Window, &mut App) -> Entity<RootView<H>> {
    let alert = cx.new(AppErrorAlert::new);
    window_root(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        alert,
        updates,
        move |_, cx| GpuiWindowTheme::fixed(theme, cx),
        move |root, _, cx| {
            root.load_host(
                host,
                sorts,
                restore,
                report_screen,
                computer,
                build,
                first,
                problems,
                cx,
            )
        },
    )
}

fn window_root<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    reporter: diagnostics::Reporter,
    fonts: io::Result<()>,
    alert: Entity<AppErrorAlert>,
    updates: Updates,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
    start: impl FnOnce(&mut RootView<H>, &mut Window, &mut Context<RootView<H>>) + 'static,
) -> impl FnOnce(&mut Window, &mut App) -> Entity<RootView<H>> {
    let font_failure = match fonts {
        Ok(()) => None,
        Err(error) => {
            diagnostics::report_font(&reporter, &error);
            Some(format!("{:#}", CauseChain(&error)))
        }
    };
    let (initial, locale_failure) = match preferences() {
        Ok(preferences) => (preferences, None),
        Err(error) => {
            diagnostics::report_locale(&reporter, &error);
            let english =
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
            (english, Some(format!("{:#}", CauseChain(&error))))
        }
    };
    let strings = Strings::new(initial.resolve(), bugs).into_entity(cx);
    focus::bind_keys(cx);
    let bundled_fonts = font_failure.is_none();
    let failures: Vec<String> = font_failure.into_iter().chain(locale_failure).collect();
    move |window, cx| {
        window_titles::set_window_title(window, WINDOW_TITLE, cx);
        let theme = window_theme(window, cx);
        // The Windows workflow reads the rendered window's adapter from
        // stdout. A startup error screen must not pass the launch check.
        #[cfg(all(windows, bae_windows_launch_test))]
        {
            let started = failures.is_empty();
            let reported = failures.clone();
            window.on_next_frame(move |window, cx| {
                use std::io::Write;

                let mut output = io::stdout().lock();
                for cause in &reported {
                    if let Err(error) = writeln!(output, "bae could not start. {cause}") {
                        diagnostics::log_failure("Report the startup failure", &error);
                    }
                }
                let report = match window.gpu_specs() {
                    Some(gpu) => writeln!(
                        output,
                        "started={started} visible={} Direct3D 11 software={} adapter={}",
                        window.is_visible(),
                        gpu.is_software_emulated,
                        gpu.device_name
                    ),
                    None => writeln!(output, "GPUI could not identify the window adapter"),
                };
                if let Err(error) = report {
                    diagnostics::log_failure("Report the window adapter", &error);
                }
                cx.quit();
            });
        }
        cx.new(|cx: &mut Context<RootView<H>>| {
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Some(updates) = &updates {
                updates::AppUpdates::follow_window(
                    updates,
                    window,
                    cx,
                    RootView::restart_for_update,
                );
            }
            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            let _ = updates;
            let library_reporter = reporter.clone();
            cx.observe_window_activation(window, move |view, window, cx| {
                if window.is_window_active() {
                    view.came_to_front();
                    view.retry_locked_open(cx);
                    view.refresh_device_time_zone(cx);
                    match preferences() {
                        Ok(preferences) => {
                            view.strings.update(cx, |strings, cx| {
                                strings.refresh(preferences.resolve(), cx)
                            });
                            view.refresh_sort_language(cx);
                        }
                        Err(error) => diagnostics::report_locale(&reporter, &error),
                    }
                }
            })
            .detach();
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let observer = cx.observe_in(&theme, window, |_, _, window, _| window.refresh());
            let decorations = cx.observe_window_appearance(window, |_, window, _| window.refresh());
            let wake_root = cx.weak_entity();
            let wake_observer = cx.on_system_wake(move |cx| {
                wake_root.update_unless_released(cx, |view, cx| {
                    view.retry_locked_open(cx);
                    view.refresh_device_time_zone(cx);
                });
            });
            let file_panels = FilePanels::new(window, cx);
            let weak = cx.weak_entity();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |view, cx| view.should_close(window.window_handle(), cx))
                    .unwrap_or(true)
            });
            cx.on_app_quit(|view, cx| view.shutdown(cx)).detach();
            cx.on_release(|view, cx| view.shutdown(cx).detach()).detach();
            let presentations = cx.new(|cx| {
                Presentations::new(
                    focus.clone(),
                    theme.clone(),
                    strings.clone(),
                    bundled_fonts,
                    window,
                    cx,
                )
            });
            let error_alert = cx.new(|cx| {
                ErrorAlert::new(alert.clone(), presentations.clone(), strings.clone(), window, cx)
            });
            let screen = if failures.is_empty() {
                AppScreen::Loading(LoadingWork::FindingLibraries)
            } else {
                let failure = cx.new(|cx| {
                    StartupFailure::new(
                        strings.clone(),
                        theme.clone(),
                        bundled_fonts,
                        failures.join("\n"),
                        presentations.downgrade(),
                        cx,
                    )
                });
                AppScreen::StartupFailure(failure)
            };
            let mut root = RootView {
                focus,
                strings,
                theme,
                reporter: library_reporter,
                screen,
                welcome: None,
                setup_bar: None,
                add_library: None,
                lifecycle: LibraryLifecycle::new(cx),
                retry_focus: cx.focus_handle().tab_stop(true),
                _theme_observer: observer,
                _decoration_observer: decorations,
                frame: GpuiWindow::new(cx),
                _wake_observer: wake_observer,
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                _unlock_listener: None,
                file_panels,
                artwork_analyzer: GpuiArtworkAnalyzer::new(),
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                media: None,
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                updates,
                window: window.window_handle(),
                limits: None,
                opens: Vec::new(),
                alert,
                presentations,
                bundled_fonts,
                settings_companion: None,
                storage_companion: None,
                rename_read: Task::ready(()),
                _error_alert: error_alert,
            };
            if matches!(root.screen, AppScreen::Loading(_)) {
                start(&mut root, window, cx);
            }
            root.follow_screen_limits(window, cx);
            root
        })
    }
}

#[cfg(test)]
mod clipboard_tests;

#[cfg(test)]
mod desktop_move_words;

#[cfg(test)]
mod desktop_strings_tests;

#[cfg(test)]
mod focus_tests;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
mod library_session_tests;

#[cfg(test)]
mod library_shutdown_coordinator_tests;

// The page is Windows' and Linux's, and its PDF is Linux's.
#[cfg(all(test, target_os = "linux"))]
mod restore_page_tests;

#[cfg(all(test, target_os = "linux"))]
mod desktop_picker_result_tests;

#[cfg(all(test, target_os = "linux"))]
mod input_tests;
