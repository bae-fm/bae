use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    bridge_words::{DisplayError, LocalizedFailure},
    restore_preference::GpuiRestorePreference,
    text, BridgeCancellation, BridgeError, BridgeErrorCategory, BridgeMessage, BridgeOpenError,
    BridgeScreen, BridgeUnfinishedRemoval, CauseChain,
};
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    unless_released::{UpdateUnlessClosed, UpdateUnlessReleased},
};
use bae_gpui_bae_kit_services::{
    HostStartError, HostWiring, LaunchProblems, LibraryBootstrapHost, LibraryRemovals,
    PreparedLibrary, ResetLibrary, WelcomeListings,
};
use bae_gpui_bae_kit_store::UnansweredCount;
#[cfg(debug_assertions)]
use bae_gpui_bae_kit_views::test_work::{TestWork, Work};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::{
    app_error_alert::ErrorFix, desktop_services::DesktopServices,
    import_folder_entry::open_targets, load_error::LoadError, this_computer::ThisComputer,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_settings_window::{BuildStamp, FolderOpener};
use bae_gpui_welcome_screen::{LibraryRestore, ResetPrompt};
use gpui::{AnyWindowHandle, App, AppContext, Context, Entity, WindowId};

use crate::{
    app_screen::{AppScreen, LoadingWork, ProgressScreen},
    app_service::AppService,
    application_services::ApplicationServices,
    diagnostics::log_failure,
    instance::{Edition, OpenRequest},
    launch_notice::show_folder_without_library,
    library_shutdown_coordinator::LibraryShutdownCoordinator,
    restore_choice::choose_restore,
    startup_failure::StartupFailure,
    RootView,
};

mod add_library;
mod closing;
mod copy_reset;
use closing::WindowClose;
#[cfg(all(feature = "dev-reset", unix))]
mod dev_reset;
mod library_main_window;
/// The windows that show the open library beside its main window.
mod library_windows;
mod opening;
mod operation;
use opening::{LibraryOpen, OpenCall, SignedInReset};
use operation::{Finishing, LibraryOperation};
mod panel_openers;
mod setup_screens;
mod window_limits;
mod window_menu_bar;

pub(crate) use add_library::AddLibrarySheet;

#[derive(Debug, thiserror::Error)]
#[error("The library host has not started")]
pub struct SwitchLibraryError;

/// The open library starts to close, or another one has opened.
pub(crate) struct LibraryChanged;

/// What the main window tells the process about a quit that has a library to close first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitChange {
    Started,
    /// bae stays open: the close or the save failed, or another request replaced the window's
    /// close.
    Cancelled,
}

/// What a window does first over its library host.
pub enum FirstRequest {
    /// Reads this computer's libraries and opens the one it opens first.
    Discover,
    /// A development build's `--dev-reset` launch: removes bae's state from this computer, makes
    /// one library from the profile file at `profile` and opens it.
    #[cfg(all(feature = "dev-reset", unix))]
    DevReset { profile: String },
}

pub(super) struct PendingOpen {
    request: OpenRequest,
    edition: Edition,
}

#[derive(Clone)]
pub(super) enum LibraryRequest {
    /// Starts the app: core opens the first library.
    Discover,
    Open(String),
    FinishResetSignedIn(SignedInReset),
    /// Reset this computer's copy of a library. A reset that fails returns to the screen that
    /// offered it, and one whose sign-in is cancelled returns there with the failure the screen
    /// showed, the third field.
    Reset(ResetLibrary, ResetPrompt, Option<LoadError>),
    /// Close the open library and show this in its place.
    Close(AfterClose),
    /// Run the dev reset of the profile file at this path.
    #[cfg(all(feature = "dev-reset", unix))]
    DevReset(String),
    CloseWindow(AnyWindowHandle),
}

/// What the window shows once the person's choice has closed the open library.
#[derive(Clone)]
pub(super) enum AfterClose {
    /// The welcome, with the device's libraries.
    Welcome,
    /// The restore over this computer's copy of a library with the person's current code, which
    /// says `warning` first.
    Restore { library_id: String, warning: BridgeMessage },
}

type OpenPrepared<H> = Box<dyn FnOnce() -> Result<Arc<H>, BridgeOpenError> + Send>;

/// A create, restore, join or reset's open store, with the error a partly finished one reported.
struct Prepared<H> {
    open: OpenPrepared<H>,
    warning: Option<BridgeError>,
}

/// What is made over a started host, which `ApplicationServices` makes once.
pub(super) struct HostServices<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    host: Arc<H>,
    wiring: HostWiring<H>,
    library_listing: Entity<WelcomeListings>,
    /// Opens the folder that *Open library folder* asks for.
    folders: Entity<FolderOpener>,
    library_removals: Entity<LibraryRemovals<H>>,
    launch_problems: LaunchProblems,
    computer: ThisComputer,
    build: BuildStamp,
    sorts: BrowseSortPreferences,
    /// Whether the next open restores the last session, which Settings › Playback changes.
    restore: Entity<GpuiRestorePreference>,
    /// Reports a screen the person opened to telemetry.
    report_screen: Rc<dyn Fn(BridgeScreen)>,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> HostServices<H> {
    pub(super) fn new(
        host: Arc<H>,
        reporter: BugReports,
        launch_problems: LaunchProblems,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        report_screen: Rc<dyn Fn(BridgeScreen)>,
        computer: ThisComputer,
        build: BuildStamp,
        cx: &mut App,
    ) -> Self {
        let restore = cx.new(|_| restore);
        let wiring = HostWiring::new(host.clone(), reporter, UnansweredCount::default());
        let library_listing = cx.new(|_| WelcomeListings::default());
        let folders = cx.new(|_| FolderOpener::new(computer.open_folder.clone()));
        let library_removals = cx.new(|_| LibraryRemovals::new(wiring.clone(), log_feed_failure));
        Self {
            host,
            wiring,
            library_listing,
            folders,
            library_removals,
            launch_problems,
            computer,
            build,
            sorts,
            restore,
            report_screen,
        }
    }
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> Clone for HostServices<H> {
    fn clone(&self) -> Self {
        Self {
            host: self.host.clone(),
            wiring: self.wiring.clone(),
            library_listing: self.library_listing.clone(),
            folders: self.folders.clone(),
            library_removals: self.library_removals.clone(),
            launch_problems: self.launch_problems.clone(),
            computer: self.computer.clone(),
            build: self.build,
            sorts: self.sorts.clone(),
            restore: self.restore.clone(),
            report_screen: self.report_screen.clone(),
        }
    }
}

pub(super) struct LibraryLifecycle<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    services: Option<HostServices<H>>,
    service: Option<AppService<H::Handle>>,
    operation: Option<LibraryOperation>,
    shutdown: LibraryShutdownCoordinator,
    /// Why the last switch from the open library failed, which Activity follows.
    load_error: Entity<Option<LoadError>>,
    closing_window: Option<WindowClose>,
    /// A reset of a copy that was behind, until its library opens again.
    copy_reset: Option<copy_reset::CopyReset>,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> LibraryLifecycle<H> {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            services: None,
            service: None,
            operation: None,
            shutdown: LibraryShutdownCoordinator::default(),
            load_error: cx.new(|_| None),
            closing_window: None,
            copy_reset: None,
        }
    }
}

impl RootView {
    pub(super) fn start(
        &mut self,
        application: ApplicationServices,
        first: FirstRequest,
        cx: &mut Context<Self>,
    ) {
        let background = cx.background_executor().clone();
        let key = Rc::new(());
        let wanted = Rc::downgrade(&key);
        #[cfg(debug_assertions)]
        let pending = TestWork::begin(cx, "Start library host", Work::Command);
        let starting = application.start_host(&background);
        let work = cx.spawn(async move |weak, cx| {
            #[cfg(debug_assertions)]
            let _pending = pending;
            match starting.await {
                Ok(host) if wanted.strong_count() != 0 => {
                    weak.update_unless_released(cx, |root, cx| {
                        let reporter = root.reporter.bug_reports();
                        let services = application.over_host(host, reporter, cx);
                        root.load_services(services, first, cx);
                    });
                }
                Ok(_) => {}
                Err(failure) => {
                    let (error, category): (&(dyn std::error::Error + 'static), _) = match &failure
                    {
                        HostStartError::Home(error) => (error.as_ref(), None),
                        HostStartError::Directory(error) | HostStartError::Host(error) => {
                            match error {
                                BridgeError::Diagnostic { category, .. } => {
                                    (error, Some(category.clone()))
                                }
                                _ => (error, None),
                            }
                        }
                    };
                    log_failure("Start the library host", error);
                    if wanted.strong_count() != 0 {
                        let causes = format!("{:#}", CauseChain(error));
                        weak.update_unless_released(cx, |root, cx| {
                            root.show_host_failure(category, causes, cx)
                        });
                    }
                }
            }
        });
        let (cancellation, finishing) = (BridgeCancellation::new(), Rc::default());
        self.lifecycle.operation = Some(LibraryOperation::new(key, cancellation, finishing, work));
    }

    fn show_host_failure(
        &mut self,
        category: Option<BridgeErrorCategory>,
        causes: String,
        cx: &mut Context<Self>,
    ) {
        let strings = self.strings.clone();
        let theme = self.theme.clone();
        let presentations = self.presentations.downgrade();
        let failure = cx.new(|cx| {
            StartupFailure::host_failure(strings, theme, category, causes, presentations, cx)
        });
        self.set_screen(AppScreen::StartupFailure(failure), cx);
    }
}

#[cfg(debug_assertions)]
const CHANGE_LIBRARY_SESSION: &str = "Change library session";

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub const SESSION_CHANGE_WORK: &'static str = CHANGE_LIBRARY_SESSION;

    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn unanswered_reads(&self) -> usize {
        self.lifecycle.services.as_ref().map_or(0, |services| services.wiring.unanswered().value())
    }

    /// The error `window`'s alert shows.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn shown_error<'a>(&self, window: gpui::WindowId, cx: &'a App) -> Option<&'a DisplayError> {
        self.alert.read(cx).shown_error(window)
    }

    /// Why the last switch from the open library failed, for Activity to show over it.
    pub fn load_error<'a>(&'a self, cx: &'a App) -> Option<&'a LoadError> {
        self.lifecycle.load_error.read(cx).as_ref()
    }

    fn set_load_error(&self, error: Option<LoadError>, cx: &mut App) {
        self.lifecycle.load_error.update(cx, |shown, cx| {
            *shown = error;
            cx.notify();
        });
    }

    /// Opens the locked library once more, as each sign that the person is back asks: *Try again*,
    /// the window's activation, the computer's wake and the session's unlock.
    pub fn retry_locked_open(&mut self, cx: &mut Context<Self>) {
        if let AppScreen::KeychainLocked { library_id } = &self.screen {
            self.request(LibraryRequest::Open(library_id.clone()), cx);
        }
    }

    /// Opens the requested library, and closes the current one once the new one has opened.
    pub fn switch_library(
        &mut self,
        id: String,
        cx: &mut Context<Self>,
    ) -> Result<(), SwitchLibraryError> {
        if self.lifecycle.services.is_none() {
            return Err(SwitchLibraryError);
        }
        self.request(LibraryRequest::Open(id), cx);
        Ok(())
    }

    /// Opens the store a create, restore, join or reset returned, as [`Self::switch_library`] does,
    /// except that this follows from an earlier request: its quit goes on and its failure stays.
    pub fn open_prepared_library<P: PreparedLibrary<Handle = H::Handle>>(
        &mut self,
        prepared: Arc<P>,
        warning: Option<BridgeError>,
        cx: &mut Context<Self>,
    ) -> Result<(), SwitchLibraryError> {
        let Some(services) = &self.lifecycle.services else {
            return Err(SwitchLibraryError);
        };
        let restore_playback = services.restore.read(cx).on();
        let request = LibraryRequest::Open(prepared.library_id());
        let open = Box::new(move || prepared.open(restore_playback));
        self.perform(request, Some(Prepared { open, warning }), cx);
        Ok(())
    }

    /// Tells core that a window of the app became active, once the library host has started.
    pub(super) fn came_to_front(&self) {
        if let Some(services) = &self.lifecycle.services {
            services.host.came_to_front();
        }
    }

    pub(super) fn refresh_device_time_zone(&mut self, cx: &App) {
        if let Some(service) = &mut self.lifecycle.service {
            service.shared_mut().refresh_device_time_zone(cx);
        }
    }

    pub(super) fn refresh_sort_language(&mut self, cx: &App) {
        if let Some(service) = &mut self.lifecycle.service {
            service.refresh_sort_language(cx);
        }
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn load_host(
        &mut self,
        host: Arc<H>,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        report_screen: Rc<dyn Fn(BridgeScreen)>,
        computer: ThisComputer,
        build: BuildStamp,
        first: FirstRequest,
        problems: LaunchProblems,
        cx: &mut Context<Self>,
    ) {
        let reporter = self.reporter.bug_reports();
        let services = HostServices::new(
            host,
            reporter,
            problems,
            sorts,
            restore,
            report_screen,
            computer,
            build,
            cx,
        );
        self.load_services(services, first, cx);
    }

    fn load_services(
        &mut self,
        services: HostServices<H>,
        first: FirstRequest,
        cx: &mut Context<Self>,
    ) {
        self.report_unread_appearance(cx);
        self.report_unread_restore(&services, cx);
        self.lifecycle.services = Some(services);
        let request = match first {
            FirstRequest::Discover => LibraryRequest::Discover,
            #[cfg(all(feature = "dev-reset", unix))]
            FirstRequest::DevReset { profile } => LibraryRequest::DevReset(profile),
        };
        self.request(request, cx);
    }

    /// Says in the window's alert that bae can't read the saved appearance, so it uses the default.
    fn report_unread_appearance(&self, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let preferences = cx.global::<GpuiAppearancePreferences>();
        let Some(failure) = preferences.read_failure(strings) else { return };
        let line = text!(strings, Core, "ui.gpui.settings.appearance.unread_alert");
        let error = DisplayError { line: line.into_owned(), ..failure };
        let window = self.window.window_id();
        self.alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
    }

    /// Says in the window's alert that bae can't read Restore on launch, so the library it opens
    /// restores nothing. The alert's button turns it on.
    fn report_unread_restore(&self, services: &HostServices<H>, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let Some(failure) = services.restore.read(cx).read_failure(strings) else { return };
        let line = text!(strings, Core, "ui.gpui.settings.playback.restore_unread_alert");
        let label = text!(strings, Core, "ui.gpui.settings.playback.restore_turn_on");
        let error = DisplayError { line: line.into_owned(), ..failure };
        let (restore, alert, strings) =
            (services.restore.clone(), self.alert.clone(), self.strings.clone());
        let fix = ErrorFix {
            label: label.into_owned(),
            run: Rc::new(move |window, cx| {
                choose_restore(true, &restore, &alert, &strings, window, cx)
            }),
        };
        let window = self.window.window_id();
        self.alert.update(cx, |alert, cx| alert.report_with_fix(window, error, fix, cx));
    }

    /// Says `error` in `window`'s alert. An error with no line, such as a cancellation, shows
    /// nothing.
    fn alert_failure(
        &self,
        window: WindowId,
        error: &BridgeError,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(shown) = error.display_error(self.strings.read(cx)) {
            self.alert.update(cx, |alert, cx| alert.report(window, shown, title, cx));
        }
    }

    fn set_screen(&mut self, screen: AppScreen<H>, cx: &mut Context<Self>) {
        // A welcome screen lasts as long as the screen that shows it.
        self.welcome = match (&screen, &self.lifecycle.service) {
            (AppScreen::Home, None) => self.make_welcome(None, None, cx),
            (AppScreen::RestoreRequired { library_id, warning }, _) => {
                let (library_id, warning) = (library_id.clone(), warning.clone());
                self.make_welcome(Some(LibraryRestore::Over { library_id, warning }), None, cx)
            }
            (AppScreen::RestoreUnfinished { library_id, finishing }, _) => {
                let (library_id, finishing) = (library_id.clone(), finishing.clone());
                self.make_welcome(Some(LibraryRestore::Finish { library_id, finishing }), None, cx)
            }
            _ => None,
        };
        self.screen = screen;
        if !matches!(self.screen, AppScreen::Home) {
            self.close_add_library(cx);
        }
        cx.notify();
        self.deliver_opens(cx);
        // The screen changes without its window at hand.
        let (window, root) = (self.window, cx.weak_entity());
        cx.defer(move |cx| {
            // A window that closed meanwhile has no size to limit.
            window.update_unless_closed(cx, |window, cx| {
                root.update_unless_released(cx, |root, cx| {
                    root.follow_screen_limits(window, cx);
                    root.follow_setup_bar(window, cx);
                    root.follow_main_window(window, cx);
                    // A request that stopped a quit may show the library again.
                    if matches!(root.screen, AppScreen::Home) {
                        root.reset_copy_behind(cx);
                    }
                });
            });
        });
    }

    /// Take in the folders a launch names once a library is open, or say that one must be.
    pub fn receive_open(&mut self, request: OpenRequest, edition: Edition, cx: &mut Context<Self>) {
        if !request.arguments.is_empty() {
            self.opens.push(PendingOpen { request, edition });
            self.deliver_opens(cx);
        }
    }

    fn deliver_opens(&mut self, cx: &mut Context<Self>) {
        match (&self.screen, &self.lifecycle.service) {
            (AppScreen::Loading(_), _) => {}
            (AppScreen::Home, Some(service)) => {
                for PendingOpen { request, .. } in std::mem::take(&mut self.opens) {
                    let targets = open_targets(&request.directory, &request.arguments);
                    service.open_targets(self.window.window_id(), targets, cx);
                }
            }
            (
                AppScreen::Home
                | AppScreen::StartupFailure(_)
                | AppScreen::KeychainLocked { .. }
                | AppScreen::ResetRequired { .. }
                | AppScreen::RestoreRequired { .. }
                | AppScreen::RestoreUnfinished { .. },
                _,
            ) => {
                if let Some(PendingOpen { edition, .. }) = self.opens.drain(..).next_back() {
                    show_folder_without_library(cx, edition, &self.strings);
                }
            }
        }
    }

    /// The home, for a request that ends with nothing to report.
    fn show_home(&mut self, cx: &mut Context<Self>) {
        self.set_screen(AppScreen::Home, cx);
    }

    /// A locked keychain takes the window until the person retries.
    fn show_keychain_locked(&mut self, library_id: String, cx: &mut Context<Self>) {
        self.set_screen(AppScreen::KeychainLocked { library_id }, cx);
    }

    /// Records the removal that stopped partway, which the welcome screen shows, or that none did.
    fn record_unfinished_removal(
        &mut self,
        removal: Option<BridgeUnfinishedRemoval>,
        cx: &mut Context<Self>,
    ) {
        if let Some(removal) = &removal {
            log_failure("Finish removing the library", &removal.error);
        }
        let services = self.lifecycle.services.as_ref().expect("a removal runs on the host");
        services.library_removals.update(cx, |removals, _| removals.record_unfinished(removal));
    }

    /// A new request, which replaces why the last one failed, and cancels a quit that the
    /// window's close waits on unless it is that close. What follows from an earlier request
    /// runs through `perform`: the failure stays, and the quit goes on.
    pub(super) fn request(&mut self, request: LibraryRequest, cx: &mut Context<Self>) {
        if !matches!(request, LibraryRequest::CloseWindow(_)) {
            self.stop_closing_window(cx);
        }
        self.set_load_error(None, cx);
        self.perform(request, None, cx);
    }

    fn perform(
        &mut self,
        request: LibraryRequest,
        prepared: Option<Prepared<H::Handle>>,
        cx: &mut Context<Self>,
    ) {
        let services =
            self.lifecycle.services.clone().expect("library requests use the running host");
        let key = Rc::new(());
        let wanted = Rc::downgrade(&key);
        // The quit sends the cancel of the operation it leaves, if bae stays open after all.
        let (prior, cancellation) = match (self.lifecycle.operation.take(), &request) {
            (None, _) => (None, BridgeCancellation::new()),
            (Some(operation), LibraryRequest::CloseWindow(_)) => {
                let (prior, cancellation) = operation.leave();
                (Some(prior), cancellation)
            }
            (Some(operation), _) => (Some(operation.supersede()), BridgeCancellation::new()),
        };
        let open_id =
            self.lifecycle.service.as_ref().map(|service| service.shared().library_id(cx));
        let already_open = prepared.is_none()
            && matches!(&request, LibraryRequest::Open(id) if open_id == Some(id.as_str()));
        // An open keeps the open library until the next one has opened, and a reset of another
        // library keeps it too. Every other request closes it first.
        let previous = match request {
            LibraryRequest::Open(_) | LibraryRequest::FinishResetSignedIn(_) => {
                if let Some(open) = self.lifecycle.service.as_mut().filter(|_| !already_open) {
                    open.end_file_panels();
                }
                None
            }
            LibraryRequest::Reset(ref reset, ..) if open_id != Some(reset.library_id()) => None,
            _ => self.lifecycle.service.take(),
        };
        if previous.is_some() {
            self.library_changed(cx);
        }
        // A close that runs keeps its steps on screen until it answers.
        let running = self.lifecycle.shutdown.pending();
        if already_open {
            self.set_screen(AppScreen::Home, cx);
        } else if running.is_none()
            // A sign-in's own screen comes with its request.
            && !matches!(request, LibraryRequest::FinishResetSignedIn(_))
            // An open from the locked screen leaves it at once, so that a second sign that
            // the person is back finds no locked library.
            && (self.lifecycle.service.is_none()
                || matches!(self.screen, AppScreen::KeychainLocked { .. }))
        {
            self.set_screen(AppScreen::Loading(LoadingWork::FindingLibraries), cx);
        }
        let closing = previous.map(|service| {
            let (closing, steps) = services.wiring.closing_steps(log_progress_failure, cx);
            let view = GpuiProgressContainer::of_steps(
                |strings| text!(strings, Localizable, "Closing the library…"),
                steps.steps(),
                self.strings.clone(),
                self.theme.clone(),
                cx,
            );
            let screen = LoadingWork::Closing(ProgressScreen { view, _read: steps });
            self.set_screen(AppScreen::Loading(screen), cx);
            self.close_open_library(service, closing, cx)
        });
        let closing = closing.or(running);
        // A reset of the open library starts once that library has closed.
        let resetting = match &request {
            LibraryRequest::Reset(reset, offered, _) if closing.is_none() => {
                Some(self.start_reset(&services, reset.clone(), offered.from.clone(), cx))
            }
            _ => None,
        };
        #[cfg(all(feature = "dev-reset", unix))]
        let dev_resetting = match &request {
            LibraryRequest::DevReset(profile) => {
                Some(self.start_dev_reset(&services, profile.clone(), cx))
            }
            _ => None,
        };
        cx.notify();
        let control = cancellation.clone();
        let finishing = Rc::new(Finishing::default());
        let runs_finishing = finishing.clone();
        #[cfg(debug_assertions)]
        let pending = TestWork::begin(cx, CHANGE_LIBRARY_SESSION, Work::Command);
        let work = cx.spawn(async move |weak, cx| {
            #[cfg(debug_assertions)]
            let _pending = pending;
            let left = match prior {
                Some(prior) => prior.ended_or_finishing().await,
                None => None,
            };
            if let Some(closing) = closing {
                // A failed close ends the library too, so the request goes on after it. A window
                // stays open to say why, and the next close quits.
                if closing.await.is_err() && matches!(request, LibraryRequest::CloseWindow(_)) {
                    if wanted.strong_count() != 0 {
                        weak.update_unless_released(cx, |root, cx| {
                            root.stop_closing_window(cx);
                            root.show_home(cx);
                        });
                    }
                    if let Some(left) = left {
                        control.cancel();
                        left.await;
                    }
                    return;
                }
            }
            if wanted.strong_count() == 0 || already_open {
                // The newer request cancelled what the quit left.
                if let Some(left) = left {
                    left.await;
                }
                return;
            }
            let open = match request {
                LibraryRequest::Open(id) => match prepared {
                    Some(prepared) => LibraryOpen::Prepared(id, prepared),
                    None => LibraryOpen::Call(OpenCall::ById(id)),
                },
                LibraryRequest::Discover => LibraryOpen::Call(OpenCall::First),
                LibraryRequest::FinishResetSignedIn(reset) => {
                    LibraryOpen::Call(OpenCall::AfterSignIn(reset))
                }
                LibraryRequest::Reset(reset, offered, shown_before) => {
                    let running = match resetting {
                        Some(running) => running,
                        None => {
                            // A released view has no window left to reset for.
                            let Ok(running) = weak.update(cx, |root, cx| {
                                root.start_reset(&services, reset.clone(), offered.from.clone(), cx)
                            }) else {
                                return;
                            };
                            running
                        }
                    };
                    running.finish(reset, offered, shown_before, weak, wanted, cx).await;
                    return;
                }
                LibraryRequest::Close(after) => {
                    weak.update_unless_released(cx, |root, cx| match after {
                        AfterClose::Welcome => root.show_home(cx),
                        AfterClose::Restore { library_id, warning } => {
                            root.set_screen(AppScreen::RestoreRequired { library_id, warning }, cx)
                        }
                    });
                    return;
                }
                #[cfg(all(feature = "dev-reset", unix))]
                LibraryRequest::DevReset(_) => {
                    let reset = dev_resetting.expect("a dev reset request started its reset");
                    let Some(id) = Self::finish_dev_reset(reset, &weak, &wanted, cx).await else {
                        return;
                    };
                    LibraryOpen::Call(OpenCall::ById(id))
                }
                LibraryRequest::CloseWindow(window) => {
                    window.update_unless_closed(cx, |window, cx| {
                        window.remove_window();
                        // A released view has no quit left to finish.
                        weak.update_unless_released(cx, |root, cx| root.finish_app_quit(cx));
                    });
                    return;
                }
            };
            Self::open(weak, services, open, control, runs_finishing, wanted, cx).await;
        });
        self.lifecycle.operation = Some(LibraryOperation::new(key, cancellation, finishing, work));
    }
}

fn log_progress_failure(error: BridgeError, _: &mut App) {
    log_failure("Read library progress", &error);
}

fn log_feed_failure(error: BridgeError) {
    log_failure("Read library progress", &error);
}
