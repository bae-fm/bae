use std::{io, path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{LibraryStateWords, LocalizedFailure},
    text, BridgeDiagnostics, BridgeError, BridgeErrorCategory, BridgeOpenError,
    BridgeUnfinishedRemoval, CauseChain,
};
use bae_gpui_bae_kit_services::{
    close_library, BaeHost, HostStartError, HostWiring, LibraryClosing, LibraryDiscovery,
    LibraryHost, LibraryOpenFailure, LibraryOpening, LibrarySession, LibrarySessionOpener,
    LibrarySetupSteps, PreparedLibrary,
};
#[cfg(debug_assertions)]
use bae_gpui_bae_kit_views::test_work::{TestWork, Work};
use bae_gpui_services::{
    file_panels::{FilePanel, FilePanelError, FilePanelResult},
    import_folder_entry::open_targets,
    load_error::{LoadAction, LoadError},
};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, AsyncApp, BackgroundExecutor, Context, Task,
    WeakEntity, Window,
};

use crate::{
    app_screen::{AppScreen, LibraryFailure, LibraryNotice},
    app_service::AppService,
    diagnostics::log_failure,
    instance::{Edition, OpenRequest},
    launch_notice::show_folder_without_library,
    library_open_progress::{LibraryOpenProgress, LibraryWork},
    startup_failure::StartupFailure,
    RootView,
};

#[derive(Clone)]
pub struct AppRuntime(Arc<BaeHost>);

impl AppRuntime {
    pub fn application(home: io::Result<PathBuf>, diagnostics: Arc<BridgeDiagnostics>) -> Self {
        #[cfg(not(feature = "baeium"))]
        let oauth = option_env!("BAE_OAUTH_CONFIG");
        #[cfg(feature = "baeium")]
        let oauth = None;
        Self(Arc::new(BaeHost::new(diagnostics, home, oauth)))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("The library host has not started")]
pub struct SwitchLibraryError;

pub(super) struct PendingOpen {
    request: OpenRequest,
    edition: Edition,
}

#[derive(Clone)]
pub(super) enum LibraryRequest {
    Discover,
    Open(String),
    FinishRemoval,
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

pub(super) struct LibraryLifecycle<H: LibraryHost> {
    host: Option<HostWiring<H>>,
    service: Option<AppService<H::Handle>>,
    operation: Option<LibraryOperation>,
    load_error: Option<LoadError>,
    closing_window: bool,
}

impl<H: LibraryHost> LibraryLifecycle<H> {
    pub(super) fn new() -> Self {
        Self { host: None, service: None, operation: None, load_error: None, closing_window: false }
    }
}

impl RootView {
    pub(super) fn start(&mut self, runtime: AppRuntime, cx: &mut Context<Self>) {
        let AppRuntime(host) = runtime;
        let background = cx.background_executor().clone();
        let key = Rc::new(());
        let wanted = Rc::downgrade(&key);
        #[cfg(debug_assertions)]
        let pending = TestWork::begin(cx, "Start library host", Work::Command);
        let work =
            cx.spawn(async move |weak, cx| {
                #[cfg(debug_assertions)]
                let _pending = pending;
                let host = host.start(&background).await;
                match host {
                    Ok(host) if wanted.strong_count() != 0 => {
                        if let Err(error) = host.oauth_linking() {
                            log_failure("Read provider sign-in settings", error);
                        }
                        drop(weak.update(cx, |root, cx| root.load_host(host, cx)));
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
        if matches!(
            root.screen,
            AppScreen::Notice(_) | AppScreen::StartupFailure(_) | AppScreen::EmptyLibraryList
        ) {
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
        let unanswered = self.lifecycle.service.as_ref()?.unanswered_reads().clone();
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

impl<H: LibraryHost> RootView<H> {
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub const SESSION_CHANGE_WORK: &'static str = CHANGE_LIBRARY_SESSION;

    pub fn pending_locked_library_id(&self) -> Option<&str> {
        match &self.screen {
            AppScreen::Notice(notice) => notice.locked_library_id(),
            _ => None,
        }
    }

    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn unanswered_reads(&self) -> usize {
        self.lifecycle.service.as_ref().map_or(0, |service| service.unanswered_reads().value())
    }

    /// The error the open library has for `window`.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub fn shown_error<'a>(
        &self,
        window: gpui::WindowId,
        cx: &'a App,
    ) -> Option<&'a bae_gpui_bae_kit::bridge_words::DisplayError> {
        self.lifecycle.service.as_ref()?.shown_error(window, cx)
    }

    /// Why the last switch from the open library failed, for Activity to show over it.
    pub fn load_error(&self) -> Option<&LoadError> {
        self.lifecycle.load_error.as_ref()
    }

    /// Opens the requested library, and closes the current one once the new one has opened.
    pub fn switch_library(
        &mut self,
        id: String,
        cx: &mut Context<Self>,
    ) -> Result<(), SwitchLibraryError> {
        if self.lifecycle.host.is_none() {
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
        if self.lifecycle.host.is_none() {
            return Err(SwitchLibraryError);
        }
        let request = LibraryRequest::Open(prepared.library_id());
        let open = Box::new(move || prepared.open(false));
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

    pub(super) fn refresh_playback_zone(&mut self, cx: &App) {
        if let Some(service) = &mut self.lifecycle.service {
            service.refresh_playback_zone(cx);
        }
    }

    pub(super) fn refresh_sort_language(&mut self, cx: &App) {
        if let Some(service) = &mut self.lifecycle.service {
            service.refresh_sort_language(self.strings.clone(), self.window.window_id(), cx);
        }
    }

    #[cfg(test)]
    pub(super) fn active_service(&self) -> Option<&AppService<H::Handle>> {
        self.lifecycle.service.as_ref()
    }

    pub(super) fn load_host(&mut self, host: HostWiring<H>, cx: &mut Context<Self>) {
        self.lifecycle.host = Some(host);
        self.request(LibraryRequest::Discover, cx);
    }

    fn set_screen(&mut self, screen: AppScreen, cx: &mut Context<Self>) {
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
        match &self.screen {
            AppScreen::FindingLibraries | AppScreen::Progress { .. } => {}
            AppScreen::Home => {
                let service =
                    self.lifecycle.service.as_ref().expect("the library screen has a session");
                for PendingOpen { request, .. } in std::mem::take(&mut self.opens) {
                    let targets = open_targets(&request.directory, &request.arguments);
                    service.open_targets(self.window.window_id(), targets, cx);
                }
            }
            AppScreen::Idle => self.opens.clear(),
            AppScreen::EmptyLibraryList | AppScreen::StartupFailure(_) | AppScreen::Notice(_) => {
                if let Some(PendingOpen { edition, .. }) = self.opens.drain(..).next_back() {
                    show_folder_without_library(cx, edition, &self.reporter);
                }
            }
        }
    }

    fn show_notice(
        &mut self,
        failure: LibraryFailure,
        retry: Option<LibraryRequest>,
        cx: &mut Context<Self>,
    ) {
        if self.lifecycle.closing_window {
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Some(updates) = cx.try_global::<crate::updates::UpdateService>() {
                updates.cancel_quit();
            }
            self.lifecycle.closing_window = false;
        }
        let screen = if failure.is_silent() {
            AppScreen::Idle
        } else {
            AppScreen::Notice(LibraryNotice::new(failure, retry))
        };
        self.set_screen(screen, cx);
    }

    /// Shows why the open a switch asked for failed. A locked keychain takes the window until the
    /// person retries; every other failure leaves the open library on screen.
    fn show_open_failure(
        &mut self,
        id: String,
        failure: LibraryFailure,
        retry: Option<LibraryRequest>,
        cx: &mut Context<Self>,
    ) {
        if self.lifecycle.service.is_none() || matches!(failure, LibraryFailure::Locked(_)) {
            self.show_notice(failure, retry, cx);
            return;
        }
        let error = match failure {
            LibraryFailure::Open(load) => Some(load),
            LibraryFailure::Seed { error, .. } | LibraryFailure::Close(error) => {
                LoadError::open(id, BridgeOpenError::Failed { error })
            }
            LibraryFailure::Removal(removal) => {
                LoadError::open(id, BridgeOpenError::DeletionUnfinished { error: removal.error })
            }
            LibraryFailure::Discovery(_)
            | LibraryFailure::Unreadable(_)
            | LibraryFailure::Locked(_) => unreachable!("an open reports none of these"),
        };
        self.lifecycle.load_error = error;
        self.set_screen(AppScreen::Home, cx);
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
        let host = self.lifecycle.host.clone().expect("library requests use the running host");
        let key = Rc::new(());
        let wanted = Rc::downgrade(&key);
        let prior = self.lifecycle.operation.take().map(LibraryOperation::supersede);
        self.lifecycle.load_error = None;
        let open_id = self.lifecycle.service.as_ref().map(AppService::library_id);
        let already_open = prepared.is_none()
            && matches!(&request, LibraryRequest::Open(id) if open_id == Some(id.as_str()));
        // An open keeps the open library until the next one has opened. Every other request
        // closes it first.
        let previous = match request {
            LibraryRequest::Open(_) => {
                if let Some(open) = self.lifecycle.service.as_mut().filter(|_| !already_open) {
                    open.end_file_panels();
                }
                None
            }
            _ => self.lifecycle.service.take(),
        };
        if already_open {
            self.set_screen(AppScreen::Home, cx);
        } else if self.lifecycle.service.is_none() {
            self.screen = AppScreen::FindingLibraries;
        }
        let background = cx.background_executor().clone();
        let closing = previous.map(|service| {
            let closing = host.closing();
            let (view, progress) = LibraryOpenProgress::follow(
                LibraryWork::Closing,
                closing.feed_closing_steps(),
                self,
                cx,
            );
            self.screen = AppScreen::Progress { view, _read: progress };
            service.close(background.clone(), Some(closing), cx)
        });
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
                if let Err(error) = closing.await {
                    log_failure("Close the library", &error);
                    if wanted.strong_count() != 0 {
                        drop(weak.update(cx, |root, cx| {
                            root.show_notice(LibraryFailure::Close(error), None, cx)
                        }));
                        return;
                    }
                }
            }
            if wanted.strong_count() == 0 || already_open {
                return;
            }
            let id = match request {
                LibraryRequest::Open(id) => Some(id),
                LibraryRequest::Discover | LibraryRequest::FinishRemoval => {
                    let discovery = match request {
                        LibraryRequest::FinishRemoval => {
                            let setup = host.setup();
                            if weak
                                .update(cx, |root, cx| {
                                    let (view, progress) = LibraryOpenProgress::follow(
                                        LibraryWork::FinishingRemovals,
                                        setup.feed_setup_steps(),
                                        root,
                                        cx,
                                    );
                                    root.set_screen(
                                        AppScreen::Progress { view, _read: progress },
                                        cx,
                                    );
                                })
                                .is_err()
                            {
                                return;
                            }
                            match host.finish_removals(setup).await {
                                Ok(()) => host.discover().await,
                                Err(error) => Ok(LibraryDiscovery::UnfinishedRemoval(
                                    BridgeUnfinishedRemoval { error, files_remain: true },
                                )),
                            }
                        }
                        _ => host.discover().await,
                    };
                    match &discovery {
                        Ok(LibraryDiscovery::UnfinishedRemoval(removal)) => {
                            log_failure("Finish removing the library", &removal.error);
                        }
                        Ok(LibraryDiscovery::First(library)) => {
                            if let bae_gpui_bae_kit::BridgeLibraryState::Unreadable { error } =
                                &library.state
                            {
                                log_failure("Read the first library", error);
                            }
                        }
                        Err(error) => log_failure("Find the device's libraries", error),
                        Ok(LibraryDiscovery::Empty) => {}
                    }
                    if wanted.strong_count() == 0 {
                        return;
                    }
                    match weak.update(cx, |root, cx| root.apply_discovery(discovery, cx)) {
                        Ok(id) => id,
                        Err(_) => return,
                    }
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
            let opening = host.opening();
            let Ok(language) = weak.update(cx, |root, cx| {
                let (view, progress) = LibraryOpenProgress::follow(
                    LibraryWork::Opening,
                    opening.feed_open_steps(),
                    root,
                    cx,
                );
                root.set_screen(AppScreen::Progress { view, _read: progress }, cx);
                root.strings.read(cx).locales().device_language.id.to_string()
            }) else {
                return;
            };
            let opener = LibrarySessionOpener::new(background.clone(), language);
            let is_current = || wanted.strong_count() != 0;
            let (outcome, warning) = match prepared {
                Some(prepared) => {
                    (opener.open_with(prepared.open, is_current).await, prepared.warning)
                }
                None => {
                    (opener.open_by_id(host.host(), id.clone(), opening, is_current).await, None)
                }
            };
            match outcome {
                Ok(session) => {
                    Self::publish(weak, id, session, warning, background, cx).await;
                }
                Err(failure) => {
                    let notice = Self::notice_for_open_failure(failure, id.clone());
                    if let Some((failure, retry)) = notice.filter(|_| wanted.strong_count() != 0) {
                        drop(weak.update(cx, |root, cx| {
                            root.show_open_failure(id, failure, retry, cx);
                        }));
                    }
                }
            }
        });
        self.lifecycle.operation = Some(LibraryOperation { key, work });
    }

    /// Shows the opened library, then closes the one it replaces.
    async fn publish(
        weak: WeakEntity<Self>,
        id: String,
        session: LibrarySession<H::Handle>,
        warning: Option<BridgeError>,
        background: BackgroundExecutor,
        cx: &mut AsyncApp,
    ) {
        let mut open = Some(session);
        let replaced = weak.update(cx, |root, cx| {
            let session = open.take().expect("one open result");
            let mut service = AppService::new(id, session, root, cx);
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
        if let Some(session) = open {
            if let Err(error) = close_library(session.handle, &background, None).await {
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

    fn apply_discovery(
        &mut self,
        result: Result<LibraryDiscovery, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        match result {
            Ok(LibraryDiscovery::First(library)) if library.is_openable() => {
                return Some(library.id)
            }
            Ok(LibraryDiscovery::First(library)) => {
                let retry = match &library.state {
                    bae_gpui_bae_kit::BridgeLibraryState::Unreadable { error }
                        if error.offers_retry() =>
                    {
                        Some(LibraryRequest::Discover)
                    }
                    _ => None,
                };
                self.show_notice(LibraryFailure::Unreadable(library), retry, cx);
            }
            Ok(LibraryDiscovery::Empty) => self.set_screen(AppScreen::EmptyLibraryList, cx),
            Ok(LibraryDiscovery::UnfinishedRemoval(removal)) => {
                let retry = (removal.files_remain && removal.error.offers_retry())
                    .then_some(LibraryRequest::FinishRemoval);
                self.show_notice(LibraryFailure::Removal(removal), retry, cx);
            }
            Err(error) => {
                let retry = error.offers_retry().then_some(LibraryRequest::Discover);
                self.show_notice(LibraryFailure::Discovery(error), retry, cx);
            }
        }
        None
    }

    fn notice_for_open_failure(
        failure: LibraryOpenFailure,
        id: String,
    ) -> Option<(LibraryFailure, Option<LibraryRequest>)> {
        match failure {
            LibraryOpenFailure::Superseded { close_error } => {
                if let Some(error) = close_error {
                    log_failure("Close the superseded library", &error);
                }
                None
            }
            LibraryOpenFailure::SeedFailed { error, close_error } => {
                log_failure("Read the library's initial settings", &error);
                if let Some(cleanup) = &close_error {
                    log_failure(
                        "Close the library after reading its settings failed",
                        cleanup.as_ref(),
                    );
                }
                match (error, close_error) {
                    (BridgeError::Cancelled | BridgeError::ShuttingDown, Some(cleanup)) => {
                        Some((LibraryFailure::Close(*cleanup), None))
                    }
                    (error, cleanup) => {
                        let retry = error.offers_retry().then_some(LibraryRequest::Open(id));
                        Some((LibraryFailure::Seed { error, cleanup }, retry))
                    }
                }
            }
            LibraryOpenFailure::Failed(error) => {
                log_failure("Open the library", &error);
                let load = LoadError::open(id.clone(), error)?;
                let (failure, retry) = match load.action {
                    Some(LoadAction::RetryAfterUnlock) => {
                        (LibraryFailure::Locked(load.error), Some(LibraryRequest::Open(id)))
                    }
                    Some(LoadAction::Retry) => {
                        (LibraryFailure::Open(load), Some(LibraryRequest::Open(id)))
                    }
                    Some(LoadAction::FinishDeletion) => (
                        LibraryFailure::Removal(BridgeUnfinishedRemoval {
                            error: load.error,
                            files_remain: false,
                        }),
                        None,
                    ),
                    _ => (LibraryFailure::Open(load), None),
                };
                Some((failure, retry))
            }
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
                self.lifecycle.closing_window = true;
                cx.spawn(async move |weak, cx| {
                    let result = saving.await;
                    drop(weak.update(cx, |root, cx| match result {
                        Ok(()) => root.request(LibraryRequest::CloseWindow(window), cx),
                        Err(error) => {
                            log_failure("Save playback before quitting", &error);
                            root.show_notice(LibraryFailure::Close(error), None, cx);
                        }
                    }));
                })
                .detach();
                return false;
            }
        }
        if self.lifecycle.service.is_some() || matches!(self.screen, AppScreen::Progress { .. }) {
            self.lifecycle.closing_window = true;
            self.request(LibraryRequest::CloseWindow(window), cx);
            return false;
        }
        finish_app_quit(cx);
        true
    }

    pub(super) fn shutdown(&mut self, cx: &mut App) -> Task<()> {
        let prior = self.lifecycle.operation.take().map(LibraryOperation::supersede);
        self.screen = AppScreen::Idle;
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
