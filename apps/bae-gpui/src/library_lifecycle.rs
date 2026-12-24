#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
use std::io;
use std::{
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::{LibraryStateWords, LocalizedFailure},
    restore_preference::GpuiRestorePreference,
    text, BridgeError, BridgeErrorCategory, BridgeLibraryListing, BridgeLibraryState,
    BridgeOpenError, BridgeScreen, BridgeUnfinishedRemoval, BugReporter, CauseChain,
};
use bae_gpui_bae_kit_services::{
    close_library, HostStartError, HostWiring, LaunchProblems, LibraryBootstrapHost, LibraryCalls,
    LibraryRemovals, LibrarySession, LibrarySessionHandle, LibrarySessionOpener, Outcome,
    PreparedLibrary, ResetLibrary, WelcomeListings,
};
use bae_gpui_bae_kit_store::UnansweredCount;
#[cfg(debug_assertions)]
use bae_gpui_bae_kit_views::test_work::{TestWork, Work};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::{
    desktop_services::DesktopServices,
    file_panels::{FilePanel, FilePanelError, FilePanelResult},
    import_folder_entry::open_targets,
    load_error::{LoadAction, LoadError},
    this_computer::ThisComputer,
    user_defaults_codable::BrowseSortPreferences,
};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, AsyncApp, BackgroundExecutor, Context, Entity,
    Task, WeakEntity, Window,
};

use crate::{
    app_screen::{AppScreen, LoadingWork, ProgressScreen},
    app_service::AppService,
    application_services::ApplicationServices,
    diagnostics::log_failure,
    instance::{Edition, OpenRequest},
    launch_notice::show_folder_without_library,
    library_shutdown_coordinator::{LibraryShutdown, LibraryShutdownCoordinator},
    startup_failure::StartupFailure,
    RootView,
};

/// The windows that show the open library beside its main window.
mod library_windows;
mod setup_screens;
mod window_menu_bar;

#[derive(Debug, thiserror::Error)]
#[error("The library host has not started")]
pub struct SwitchLibraryError;

/// What the main window tells the process about a quit that has a library to close first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuitChange {
    Started,
    /// The close or the save failed, so bae stays open.
    Cancelled,
}

pub(super) struct PendingOpen {
    request: OpenRequest,
    edition: Edition,
}

#[derive(Clone)]
pub(super) enum LibraryRequest {
    Discover,
    Open(String),
    /// Reset this computer's copy of a library, or finish a reset that stopped partway.
    Reset(ResetLibrary),
    CloseWindow(AnyWindowHandle),
}

type OpenPrepared<H> = Box<dyn FnOnce() -> Result<Arc<H>, BridgeOpenError> + Send>;

/// A create, restore, join or reset's open store, with the error a partly finished one reported.
struct Prepared<H> {
    open: OpenPrepared<H>,
    warning: Option<BridgeError>,
}

struct LibraryOperation {
    key: Rc<()>,
    work: Task<()>,
}

impl LibraryOperation {
    fn supersede(self) -> Task<()> {
        drop(self.key);
        self.work
    }
}

/// What is made over a started host, which `ApplicationServices` makes once.
pub(super) struct HostServices<H: LibraryBootstrapHost<Handle: DesktopServices>> {
    host: Arc<H>,
    wiring: HostWiring<H>,
    library_listing: Entity<WelcomeListings>,
    library_removals: Entity<LibraryRemovals<H>>,
    launch_problems: LaunchProblems,
    computer: ThisComputer,
    sorts: BrowseSortPreferences,
    /// Whether the next open restores the last session, which Settings › Playback changes.
    restore: Entity<GpuiRestorePreference>,
    /// Reports a screen the person opened to telemetry.
    report_screen: Rc<dyn Fn(BridgeScreen)>,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> HostServices<H> {
    pub(super) fn new(
        host: Arc<H>,
        reporter: Arc<dyn BugReporter>,
        launch_problems: LaunchProblems,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        report_screen: Rc<dyn Fn(BridgeScreen)>,
        computer: ThisComputer,
        cx: &mut App,
    ) -> Self {
        let restore = cx.new(|_| restore);
        let wiring = HostWiring::new(host.clone(), reporter, UnansweredCount::default());
        let library_listing = cx.new(|_| WelcomeListings::default());
        let library_removals = cx.new(|_| LibraryRemovals::new(wiring.clone(), log_feed_failure));
        Self {
            host,
            wiring,
            library_listing,
            library_removals,
            launch_problems,
            computer,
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
            library_removals: self.library_removals.clone(),
            launch_problems: self.launch_problems.clone(),
            computer: self.computer.clone(),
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
    load_error: Option<LoadError>,
    closing_window: bool,
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> LibraryLifecycle<H> {
    pub(super) fn new() -> Self {
        Self {
            services: None,
            service: None,
            operation: None,
            shutdown: LibraryShutdownCoordinator::default(),
            load_error: None,
            closing_window: false,
        }
    }
}

impl RootView {
    pub(super) fn start(&mut self, application: ApplicationServices, cx: &mut Context<Self>) {
        let background = cx.background_executor().clone();
        let key = Rc::new(());
        let wanted = Rc::downgrade(&key);
        #[cfg(debug_assertions)]
        let pending = TestWork::begin(cx, "Start library host", Work::Command);
        let starting = application.start_host(&background);
        let work =
            cx.spawn(async move |weak, cx| {
                #[cfg(debug_assertions)]
                let _pending = pending;
                match starting.await {
                    Ok(host) if wanted.strong_count() != 0 => {
                        drop(weak.update(cx, |root, cx| {
                            let reporter = Arc::new(root.reporter.clone());
                            let services = application.over_host(host, reporter, cx);
                            root.load_services(services, cx);
                        }));
                    }
                    Ok(_) => {}
                    Err(failure) => {
                        let (error, category): (&(dyn std::error::Error + 'static), _) =
                            match &failure {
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
                            drop(weak.update(cx, |root, cx| {
                                root.show_host_failure(category, causes, cx)
                            }));
                        }
                    }
                }
            });
        self.lifecycle.operation = Some(LibraryOperation { key, work });
    }

    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub fn smoke_watch_profile(
        root: &gpui::Entity<Self>,
        cx: &mut App,
        mut on_line: impl FnMut(String, &mut App) + 'static,
    ) -> gpui::Result<bool> {
        let root = root.read(cx);
        let failed =
            matches!(root.screen, AppScreen::KeychainLocked { .. } | AppScreen::StartupFailure(_));
        // The welcome shows where the fixture's library was to open.
        if failed || root.welcome.is_some() {
            return Err(io::Error::other("The fixture's library did not open").into());
        }
        let Some(service) = &root.lifecycle.service else { return Ok(false) };
        let profile = service.profile().clone();
        on_line(profile.read(cx).line(cx), cx);
        cx.observe(&profile, move |profile, cx| on_line(profile.read(cx).line(cx), cx)).detach();
        Ok(true)
    }

    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub fn smoke_work_counts(&self) -> Option<(u64, u64)> {
        self.lifecycle.service.as_ref().map(|service| service.work_counts())
    }

    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub fn smoke_first_reads_settled(
        &self,
    ) -> Option<impl std::future::Future<Output = ()> + use<>> {
        self.lifecycle.service.as_ref()?;
        let unanswered = self.lifecycle.services.as_ref()?.wiring.unanswered().clone();
        Some(async move {
            let (mut revision, mut pending) = unanswered.snapshot();
            while pending != 0 {
                (revision, pending) = unanswered.changed_since(revision).await;
            }
        })
    }

    fn show_host_failure(
        &mut self,
        category: Option<BridgeErrorCategory>,
        causes: String,
        cx: &mut Context<Self>,
    ) {
        let strings = self.strings.clone();
        let theme = self.theme.clone();
        self.set_screen(
            AppScreen::StartupFailure(
                cx.new(|cx| StartupFailure::host_failure(strings, theme, category, causes, cx)),
            ),
            cx,
        );
    }
}

#[cfg(debug_assertions)]
const CHANGE_LIBRARY_SESSION: &str = "Change library session";

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub const SESSION_CHANGE_WORK: &'static str = CHANGE_LIBRARY_SESSION;

    pub fn pending_locked_library_id(&self) -> Option<&str> {
        match &self.screen {
            AppScreen::KeychainLocked { library_id } => Some(library_id),
            _ => None,
        }
    }

    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn unanswered_reads(&self) -> usize {
        self.lifecycle.services.as_ref().map_or(0, |services| services.wiring.unanswered().value())
    }

    /// The error `window`'s alert shows.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn shown_error<'a>(
        &self,
        window: gpui::WindowId,
        cx: &'a App,
    ) -> Option<&'a bae_gpui_bae_kit::bridge_words::DisplayError> {
        self.alert.read(cx).shown(window).map(|shown| &shown.error)
    }

    /// Why the last switch from the open library failed, for Activity to show over it.
    pub fn load_error(&self) -> Option<&LoadError> {
        self.lifecycle.load_error.as_ref()
    }

    /// Opens the locked library once more, as each sign that the person is back asks: *Retry*,
    /// the window's activation, the computer's wake and the session's unlock.
    pub fn retry_locked_open(&mut self, cx: &mut Context<Self>) {
        if let AppScreen::KeychainLocked { library_id } = &self.screen {
            self.request(LibraryRequest::Open(library_id.clone()), cx);
        }
    }

    /// Reads the libraries again as the person comes back to bae, for the open library's menu.
    pub(super) fn reload_libraries(&mut self, cx: &mut Context<Self>) {
        if self.lifecycle.service.is_none() {
            return;
        }
        let services = self.lifecycle.services.as_ref().expect("a library opens on the host");
        let (host, unanswered) = (services.host.clone(), services.wiring.unanswered());
        services.library_listing.update(cx, |listing, cx| listing.reload(host, unanswered, cx));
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

    /// Opens the store a create, restore, join or reset returned, as [`Self::switch_library`] does.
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

    /// Start a picker for the open library. An action delivered after the library closes has no session.
    pub fn open_library_file_panel<T: Send + 'static>(
        &mut self,
        panel: FilePanel<T>,
        complete: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Option<Result<(), FilePanelError>> {
        let service = self.lifecycle.service.as_ref()?;
        Some(service.open_file_panel(&mut self.file_panels, panel, self.strings.read(cx), complete))
    }

    pub(super) fn profile_view(&self) -> Option<AnyElement> {
        self.lifecycle.service.as_ref().map(AppService::profile_view)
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

    #[cfg(test)]
    pub(super) fn active_service(&self) -> Option<&AppService<H::Handle>> {
        self.lifecycle.service.as_ref()
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn load_host(
        &mut self,
        host: Arc<H>,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        report_screen: Rc<dyn Fn(BridgeScreen)>,
        computer: ThisComputer,
        cx: &mut Context<Self>,
    ) {
        let reporter = Arc::new(self.reporter.clone());
        let problems = LaunchProblems::default();
        let services = HostServices::new(
            host,
            reporter,
            problems,
            sorts,
            restore,
            report_screen,
            computer,
            cx,
        );
        self.load_services(services, cx);
    }

    fn load_services(&mut self, services: HostServices<H>, cx: &mut Context<Self>) {
        self.report_unread_restore(&services, cx);
        self.lifecycle.services = Some(services);
        self.request(LibraryRequest::Discover, cx);
    }

    /// Says in the window's alert that bae can't read Restore on launch, so the library it opens
    /// restores nothing.
    fn report_unread_restore(&self, services: &HostServices<H>, cx: &mut Context<Self>) {
        let failure = services.restore.read(cx).read_failure(self.strings.read(cx));
        let Some(error) = failure else { return };
        let window = self.window.window_id();
        self.alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
    }

    fn set_screen(&mut self, screen: AppScreen, cx: &mut Context<Self>) {
        // A welcome screen lasts as long as the screen that shows it.
        self.welcome = match (&screen, &self.lifecycle.service) {
            (AppScreen::Home, None) => self.make_welcome(None, cx),
            (AppScreen::RestoreUnfinished { library_id }, _) => {
                self.make_welcome(Some(library_id.clone()), cx)
            }
            _ => None,
        };
        self.screen = screen;
        cx.notify();
        self.deliver_opens(cx);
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
                | AppScreen::ResetUnfinished { .. }
                | AppScreen::RestoreUnfinished { .. },
                _,
            ) => {
                if let Some(PendingOpen { edition, .. }) = self.opens.drain(..).next_back() {
                    show_folder_without_library(cx, edition, &self.reporter);
                }
            }
        }
    }

    /// The window's close quits bae on Windows and Linux, the platforms bae ships it on.
    fn start_closing_window(&mut self, cx: &mut Context<Self>) {
        self.lifecycle.closing_window = true;
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        cx.emit(QuitChange::Started);
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
    }

    /// A close that the window asked for and that did not finish leaves the window open.
    fn stop_closing_window(&mut self, cx: &mut Context<Self>) {
        if !self.lifecycle.closing_window {
            return;
        }
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            if let Some(updates) = cx.try_global::<crate::updates::UpdateService>() {
                updates.cancel_quit();
            }
            cx.emit(QuitChange::Cancelled);
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = cx;
        self.lifecycle.closing_window = false;
    }

    /// The home, for a request that ends with nothing to report.
    fn show_home(&mut self, cx: &mut Context<Self>) {
        self.stop_closing_window(cx);
        self.set_screen(AppScreen::Home, cx);
    }

    /// A locked keychain takes the window until the person retries.
    fn show_keychain_locked(&mut self, library_id: String, cx: &mut Context<Self>) {
        self.stop_closing_window(cx);
        self.set_screen(AppScreen::KeychainLocked { library_id }, cx);
    }

    /// Shows why the open a switch asked for failed, over the open library, which stays on
    /// screen, or on the welcome when none is open.
    fn show_open_failure(
        &mut self,
        id: String,
        error: BridgeOpenError,
        cleanup: Option<BridgeError>,
        cx: &mut Context<Self>,
    ) {
        // Cancellation and shutdown are no failure to report: after one of them ends the settings
        // read, only a failed close is left.
        let load = LoadError::open(id.clone(), error);
        // Finishing needs nothing from the person, and only it opens the library.
        if let Some(LoadAction::ResumeReplacement(by)) =
            load.as_ref().and_then(|load| load.action.as_ref())
        {
            if let Some(cleanup) = cleanup {
                self.report_close_failure(&cleanup, cx);
            }
            self.finish_replacement(id, *by, cx);
            return;
        }
        if self.lifecycle.service.is_some() {
            self.lifecycle.load_error =
                load.or_else(|| LoadError::open(id, BridgeOpenError::Failed { error: cleanup? }));
            self.set_screen(AppScreen::Home, cx);
            return;
        }
        if let Some(cleanup) = cleanup {
            self.report_close_failure(&cleanup, cx);
        }
        self.stop_closing_window(cx);
        match load {
            Some(load) if load.action == Some(LoadAction::FinishDeletion) => {
                self.record_unfinished_removal(
                    BridgeUnfinishedRemoval { error: load.error, files_remain: false },
                    cx,
                );
            }
            load => self.lifecycle.load_error = load,
        }
        self.set_screen(AppScreen::Home, cx);
    }

    /// Shows why this device's libraries could not be listed.
    fn show_list_failure(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        log_failure("Find the device's libraries", &error);
        self.lifecycle.load_error = LoadError::list(error);
        self.show_home(cx);
    }

    /// Records a removal that stopped partway, which the welcome screen shows.
    fn record_unfinished_removal(
        &mut self,
        removal: BridgeUnfinishedRemoval,
        cx: &mut Context<Self>,
    ) {
        log_failure("Finish removing the library", &removal.error);
        let services = self.lifecycle.services.as_ref().expect("a removal runs on the host");
        services
            .library_removals
            .update(cx, |removals, _| removals.record_unfinished(Some(removal)));
    }

    /// Says that closing a library failed, over whatever the window shows next.
    fn report_close_failure(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.library_close.title").into_owned();
        // A cancelled close is no failure.
        if let Some(shown) = error.display_error(strings) {
            let window = self.window.window_id();
            self.alert.update(cx, |alert, cx| alert.report(window, shown, Some(title), cx));
        }
    }

    pub(super) fn request(&mut self, request: LibraryRequest, cx: &mut Context<Self>) {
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
        let prior = self.lifecycle.operation.take().map(LibraryOperation::supersede);
        // A request that replaces the window's close cancels the quit.
        if !matches!(request, LibraryRequest::CloseWindow(_)) {
            self.stop_closing_window(cx);
        }
        self.lifecycle.load_error = None;
        let open_id =
            self.lifecycle.service.as_ref().map(|service| service.shared().library_id(cx));
        let already_open = prepared.is_none()
            && matches!(&request, LibraryRequest::Open(id) if open_id == Some(id.as_str()));
        let resets_open = matches!(&request,
            LibraryRequest::Reset(reset) if open_id == Some(reset.library_id()));
        // An open keeps the open library until the next one has opened, and a reset of another
        // library keeps it too. Every other request closes it first.
        let previous = match request {
            LibraryRequest::Open(_) => {
                if let Some(open) = self.lifecycle.service.as_mut().filter(|_| !already_open) {
                    open.end_file_panels();
                }
                None
            }
            LibraryRequest::Reset(_) if !resets_open => None,
            _ => self.lifecycle.service.take(),
        };
        // A close that runs keeps its steps on screen until it answers.
        let running = self.lifecycle.shutdown.pending();
        if already_open {
            self.set_screen(AppScreen::Home, cx);
        } else if running.is_none()
            // An open from the locked screen leaves it at once, so that a second sign that
            // the person is back finds no locked library.
            && (self.lifecycle.service.is_none()
                || matches!(self.screen, AppScreen::KeychainLocked { .. }))
        {
            self.set_screen(AppScreen::Loading(LoadingWork::FindingLibraries), cx);
        }
        let background = cx.background_executor().clone();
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
        // A reset that waits for no close starts at once.
        let resetting = match &request {
            LibraryRequest::Reset(reset) if closing.is_none() => {
                Some(self.start_reset(&services, reset.clone(), cx))
            }
            _ => None,
        };
        cx.notify();
        #[cfg(debug_assertions)]
        let pending = TestWork::begin(cx, CHANGE_LIBRARY_SESSION, Work::Command);
        let work = cx.spawn(async move |weak, cx| {
            #[cfg(debug_assertions)]
            let _pending = pending;
            if let Some(prior) = prior {
                prior.await;
            }
            if let Some(closing) = closing {
                // A failed close ends the library too, so a reset goes on after it. A window
                // stays open to say why, and the next close quits.
                if closing.await.is_err() && matches!(request, LibraryRequest::CloseWindow(_)) {
                    if wanted.strong_count() != 0 {
                        drop(weak.update(cx, |root, cx| root.show_home(cx)));
                    }
                    return;
                }
            }
            if wanted.strong_count() == 0 || already_open {
                return;
            }
            let id = match request {
                LibraryRequest::Open(id) => Some(id),
                LibraryRequest::Discover => Self::discover(&weak, &services, &wanted, cx).await,
                LibraryRequest::Reset(reset) => {
                    let running = match resetting {
                        Some(running) => running,
                        None => {
                            let started = weak.update(cx, |root, cx| {
                                root.start_reset(&services, reset.clone(), cx)
                            });
                            let Ok(running) = started else { return };
                            running
                        }
                    };
                    running.finish(reset, weak, wanted, cx).await;
                    return;
                }
                LibraryRequest::CloseWindow(window) => {
                    drop(window.update(cx, |_, window, cx| {
                        window.remove_window();
                        finish_app_quit(cx);
                    }));
                    return;
                }
            };
            let Some(id) = id else { return };
            let Ok((opening, language, restore_playback)) = weak.update(cx, |root, cx| {
                let (opening, progress) = services.wiring.open_progress(log_progress_failure, cx);
                let view = GpuiProgressContainer::of_steps(
                    |strings| text!(strings, Localizable, "Opening the library…"),
                    progress.steps(),
                    root.strings.clone(),
                    root.theme.clone(),
                    cx,
                );
                root.set_screen(
                    AppScreen::Loading(LoadingWork::Opening(ProgressScreen {
                        view,
                        _read: progress,
                    })),
                    cx,
                );
                let language = root.strings.read(cx).locales().device_language.id.to_string();
                (opening, language, services.restore.read(cx).on())
            }) else {
                return;
            };
            let opener = {
                let (weak, sorts) = (weak.clone(), services.sorts.clone());
                let unanswered = services.wiring.unanswered().clone();
                LibrarySessionOpener::new(background.clone(), language, move |session, cx| {
                    Self::make_service(&weak, unanswered.clone(), sorts.clone(), session, cx)
                })
            };
            let is_current = || wanted.strong_count() != 0;
            let (outcome, warning) = match prepared {
                Some(prepared) => {
                    (opener.open_with(prepared.open, is_current, cx).await, prepared.warning)
                }
                None => {
                    let outcome = opener
                        .open_by_id(
                            &services.wiring,
                            id.clone(),
                            restore_playback,
                            opening,
                            is_current,
                            cx,
                        )
                        .await;
                    (outcome, None)
                }
            };
            match outcome {
                Outcome::Opened(Ok(service)) => {
                    Self::publish(weak, service, warning, background, cx).await;
                }
                Outcome::Opened(Err(session)) => {
                    if let Err(error) = close_library(session.handle, &background, None).await {
                        log_failure("Close the library whose window ended", &error);
                    }
                }
                Outcome::KeychainLocked => {
                    if wanted.strong_count() != 0 {
                        drop(weak.update(cx, |root, cx| root.show_keychain_locked(id, cx)));
                    }
                }
                Outcome::Superseded => {}
                Outcome::Failed { error, cleanup } => {
                    log_failure("Open the library", &error);
                    if let Some(cleanup) = &cleanup {
                        log_failure("Close the library after its open failed", cleanup);
                    }
                    if wanted.strong_count() != 0 {
                        drop(
                            weak.update(cx, |root, cx| {
                                root.show_open_failure(id, error, cleanup, cx)
                            }),
                        );
                    }
                }
            }
        });
        self.lifecycle.operation = Some(LibraryOperation { key, work });
    }

    /// Closes the open library for this request and each one that comes while it closes. A
    /// failure shows once, whichever request is the newest when the close gives it.
    fn close_open_library(
        &mut self,
        service: AppService<H::Handle>,
        progress: Arc<<H::Handle as LibrarySessionHandle>::Closing>,
        cx: &mut Context<Self>,
    ) -> LibraryShutdown {
        let close = service.close(cx.background_executor().clone(), Some(progress), cx);
        let close = cx.spawn(async move |weak, cx| {
            let result = close.await;
            if let Err(error) = &result {
                log_failure("Close the library", error);
                drop(weak.update(cx, |root, cx| root.report_close_failure(error, cx)));
            }
            result
        });
        self.lifecycle.shutdown.begin(close)
    }

    /// The service of an opened library, or the session itself when its window has gone.
    fn make_service(
        weak: &WeakEntity<Self>,
        unanswered: UnansweredCount,
        sorts: BrowseSortPreferences,
        session: LibrarySession<H::Handle>,
        cx: &mut App,
    ) -> Result<AppService<H::Handle>, Box<LibrarySession<H::Handle>>> {
        match weak.upgrade() {
            Some(root) => {
                Ok(root
                    .update(cx, |root, cx| AppService::new(session, sorts, root, unanswered, cx)))
            }
            None => Err(Box::new(session)),
        }
    }

    /// Finds the library to open at launch, or shows why there is none to open. A removal that
    /// stopped partway shows first.
    async fn discover(
        weak: &WeakEntity<Self>,
        services: &HostServices<H>,
        wanted: &Weak<()>,
        cx: &mut AsyncApp,
    ) -> Option<String> {
        let unfinished = services.host.clone().unfinished_removal().await;
        if wanted.strong_count() == 0 {
            return None;
        }
        let removal = match unfinished {
            Ok(removal) => removal,
            Err(error) => {
                drop(weak.update(cx, |root, cx| root.show_list_failure(error, cx)));
                return None;
            }
        };
        if let Some(removal) = removal {
            drop(weak.update(cx, |root, cx| {
                root.record_unfinished_removal(removal, cx);
                root.show_home(cx);
            }));
            return None;
        }
        services.library_removals.update(cx, |removals, _| removals.record_unfinished(None));
        let listed = cx.update(|cx| {
            services.library_listing.update(cx, |listing, cx| {
                listing.refresh(services.host.clone(), services.wiring.unanswered(), cx)
            })
        });
        let answer = listed.await;
        if wanted.strong_count() == 0 {
            return None;
        }
        weak.update(cx, |root, cx| match answer {
            Some(answer) => root.apply_listing(answer, cx),
            None => {
                tracing::debug!(
                    target: "bae_gpui",
                    "The library listing ended with no answer, so no library opens"
                );
                root.show_home(cx);
                None
            }
        })
        .ok()?
    }

    /// The first library of the listing, which core puts the active one, when it can open.
    /// Otherwise shows why there is none to open.
    fn apply_listing(
        &mut self,
        listing: Result<BridgeLibraryListing, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let first = listing.map(|listing| {
            listing.has_libraries.then(|| {
                let first = listing.libraries.into_iter().next();
                first.expect("core lists a library when the device has one")
            })
        });
        match first {
            Ok(Some(library)) if library.is_openable() => return Some(library.id),
            // The welcome lists the library with why it doesn't open.
            Ok(Some(library)) => {
                if let BridgeLibraryState::Unreadable { error } = &library.state {
                    log_failure("Read the first library", error);
                }
                self.show_home(cx);
            }
            Ok(None) => self.show_home(cx),
            Err(error) => self.show_list_failure(error, cx),
        }
        None
    }

    /// Shows the opened library, then closes the one it replaces.
    async fn publish(
        weak: WeakEntity<Self>,
        service: AppService<H::Handle>,
        warning: Option<BridgeError>,
        background: BackgroundExecutor,
        cx: &mut AsyncApp,
    ) {
        let mut open = Some(service);
        let replaced = weak.update(cx, |root, cx| {
            let mut service = open.take().expect("one open result");
            if let Some(warning) = &warning {
                let window = root.window.window_id();
                service.show_error(window, warning, None, &root.strings, cx);
            }
            let mut replaced = root.lifecycle.service.take();
            let released = replaced.as_mut().and_then(|old| old.release_media(cx));
            if released.is_none() {
                service.open_media(root, cx);
            }
            let closing = replaced.map(|old| old.close(background.clone(), None, cx));
            root.lifecycle.service = Some(service);
            root.set_screen(AppScreen::Home, cx);
            (released, closing)
        });
        if let Some(service) = open {
            let closing = cx.update(|cx| service.close(background.clone(), None, cx));
            if let Err(error) = closing.await {
                log_failure("Close the library whose window ended", &error);
            }
        }
        let Ok((released, closing)) = replaced else { return };
        if let Some(released) = released {
            released.await;
            drop(weak.update(cx, |root, cx| {
                if let Some(mut service) = root.lifecycle.service.take() {
                    service.open_media(root, cx);
                    root.lifecycle.service = Some(service);
                }
            }));
        }
        let Some(closing) = closing else { return };
        if let Err(error) = closing.await {
            log_failure("Close the replaced library", &error);
            drop(weak.update(cx, |root, cx| {
                let title =
                    text!(root.strings.read(cx), Core, "ui.load_error.replaced_close.title")
                        .into_owned();
                if let Some(service) = &root.lifecycle.service {
                    let window = root.window.window_id();
                    service.show_error(window, &error, Some(title), &root.strings, cx);
                }
            }));
        }
    }

    pub(super) fn should_close(&mut self, window: AnyWindowHandle, cx: &mut Context<Self>) -> bool {
        if !self.file_panels.can_close() || self.lifecycle.closing_window {
            return false;
        }
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        if let Some(updates) = cx.try_global::<crate::updates::UpdateService>() {
            updates.begin_quit();
            if let Some(service) = &self.lifecycle.service {
                let saving = service.save_playback();
                self.start_closing_window(cx);
                cx.spawn(async move |weak, cx| {
                    let result = saving.await;
                    drop(weak.update(cx, |root, cx| match result {
                        Ok(()) => root.request(LibraryRequest::CloseWindow(window), cx),
                        Err(error) => {
                            log_failure("Save playback before quitting", &error);
                            root.stop_closing_window(cx);
                            root.report_close_failure(&error, cx);
                        }
                    }));
                })
                .detach();
                return false;
            }
        }
        let working = match &self.screen {
            AppScreen::Loading(work) => !matches!(work, LoadingWork::FindingLibraries),
            _ => false,
        };
        if self.lifecycle.service.is_some() || working {
            self.start_closing_window(cx);
            self.request(LibraryRequest::CloseWindow(window), cx);
            return false;
        }
        finish_app_quit(cx);
        true
    }

    pub(super) fn shutdown(&mut self, cx: &mut App) -> Task<()> {
        let prior = self.lifecycle.operation.take().map(LibraryOperation::supersede);
        self.screen = AppScreen::Home;
        let service = self.lifecycle.service.take();
        let background = cx.background_executor().clone();
        let closing = service.map(|service| service.close(background, None, cx));
        cx.foreground_executor().spawn(async move {
            if let Some(prior) = prior {
                prior.await;
            }
            if let Some(closing) = closing {
                if let Err(error) = closing.await {
                    log_failure("Close the library on shutdown", &error);
                }
            }
        })
    }
}

fn log_progress_failure(error: BridgeError, _: &mut App) {
    log_failure("Read library progress", &error);
}

fn log_feed_failure(error: BridgeError) {
    log_failure("Read library progress", &error);
}

fn finish_app_quit(cx: &mut App) {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    if let Some(updates) = cx.try_global::<crate::updates::UpdateService>() {
        updates.finish_quit();
        cx.defer(|cx| cx.quit());
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let () = {
        let _ = cx;
    };
}
