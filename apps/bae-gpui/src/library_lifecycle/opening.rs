//! Starting the app and opening a library: the screen of what core does meanwhile, and of what it
//! came to.

use std::{
    borrow::Cow,
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails, strings::Strings, text, BridgeCancellation, BridgeError,
    BridgeOpenError, BridgeStartWork, BridgeStoredAt, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::{
    close_library, CallWork, LibraryBootstrap, LibraryBootstrapHost, LibraryLoading,
    LibraryOpenProgress, LibrarySession, LibrarySessionOpener, LibraryStartup, Outcome,
    RestoreFinishing, StartupAnswer,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::{
    desktop_services::DesktopServices,
    file_panels::PickPath,
    load_error::{LoadAction, LoadError},
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_welcome_screen::{reset_progress, ResetPrompt, ResetReason};
use gpui::{App, AsyncApp, BackgroundExecutor, Context, Entity, Subscription, WeakEntity};

use super::{log_feed_failure, operation::Finishing, HostServices, Prepared};
use crate::{
    app_screen::{AppScreen, LoadingWork, ProgressScreen},
    app_service::AppService,
    diagnostics::log_failure,
    RootView,
};

/// The library that a request opens.
pub(super) enum LibraryOpen<H> {
    /// A library that a call to core finds and opens.
    Call(OpenCall),
    /// The library of this id, which a create, restore, join or reset prepared.
    Prepared(String, Prepared<H>),
}

/// The call to core that finds and opens a library, and says meanwhile which work it runs.
pub(super) enum OpenCall {
    /// Starts the app, which opens the first library on this computer.
    First,
    ById(String),
    /// A library whose reset stopped as its provider refused the saved sign-in: the person signs
    /// in again, and the reset goes on.
    AfterSignIn(SignedInReset),
}

/// A reset that stopped partway, to finish through a new sign-in.
#[derive(Clone)]
pub(crate) struct SignedInReset {
    pub(super) library_id: String,
    /// Where the reset loads the library from.
    pub(super) from: BridgeStoredAt,
    /// The failure the screen showed, which it shows again when the person cancels the sign-in.
    pub(super) shown_before: Option<LoadError>,
}

impl OpenCall {
    /// What the call does first.
    fn first_work(&self) -> BridgeStartWork {
        match self {
            Self::First => BridgeStartWork::FindingLibraries,
            Self::ById(_) => BridgeStartWork::Opening,
            Self::AfterSignIn(reset) => {
                BridgeStartWork::FinishingReset { from: reset.from.clone() }
            }
        }
    }
}

/// The work of an open's call, which the window shows and a quit waits on. The open keeps this, so
/// the read goes on once the window has gone, and drops it in an update of the app, which ends the
/// read at once.
struct FollowedWork {
    _work: Entity<CallWork>,
    _heard: Subscription,
    _shown: Subscription,
}

/// What the screens of an open's call show, which the window follows from before the call starts.
struct CallProgress<H: LibraryBootstrapHost> {
    /// The steps of the open.
    opening: Rc<LibraryOpenProgress>,
    /// Where finishing a reset or a restore stands.
    finishing: Entity<LibraryBootstrap<H>>,
}

/// What the screen of an open says while no step of it runs.
fn opening_title(strings: &Strings) -> Cow<'static, str> {
    text!(strings, Localizable, "Opening the library…")
}

/// An open's answer, with the library itself when its window has gone.
type Opened<H> = Outcome<Result<AppService<H>, Box<LibrarySession<H>>>>;

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Opens the library of `open`, showing what core does, then shows what it came to unless a
    /// newer request replaced this one, which then no longer holds `wanted`.
    pub(super) async fn open(
        weak: WeakEntity<Self>,
        services: HostServices<H>,
        open: LibraryOpen<H::Handle>,
        cancellation: Arc<BridgeCancellation>,
        finishing: Rc<Finishing>,
        wanted: Weak<()>,
        cx: &mut AsyncApp,
    ) {
        let Ok(language) = weak.read_with(cx, |root, cx| {
            root.strings.read(cx).locales().device_language.id.to_string()
        }) else {
            return;
        };
        let opener = {
            let (weak, sorts) = (weak.clone(), services.sorts.clone());
            let unanswered = services.wiring.unanswered().clone();
            let zone = services.computer.time_zone.clone();
            let pick_path = services.computer.pick_path.clone();
            let background = cx.background_executor().clone();
            LibrarySessionOpener::new(background, language, zone, move |session, cx| {
                let (unanswered, sorts, pick_path) =
                    (unanswered.clone(), sorts.clone(), pick_path.clone());
                Self::make_service(&weak, unanswered, sorts, pick_path, session, cx)
            })
        };
        let is_current = || wanted.strong_count() != 0;
        let call = match open {
            LibraryOpen::Call(call) => call,
            LibraryOpen::Prepared(id, Prepared { open, warning }) => {
                if is_current() {
                    weak.update_unless_released(cx, |root, cx| root.show_prepared_open(cx));
                }
                let outcome = opener.open_with(open, warning, is_current, cx).await;
                Self::opened(weak, id, outcome, None, None, wanted, cx).await;
                return;
            }
        };
        let Ok((loading, work, restore_playback)) = weak.update(cx, |root, cx| {
            let loading = LibraryLoading::new(&services.wiring, cancellation);
            let work = root.follow_work(&loading, call.first_work(), finishing, wanted.clone(), cx);
            (loading, work, services.restore.read(cx).on())
        }) else {
            return;
        };
        let (library_id, outcome, shown_before) = match call {
            OpenCall::First => {
                let startup = opener.start(loading, restore_playback, is_current, cx).await;
                cx.update(|_| drop(work));
                Self::started(weak, startup, wanted, cx).await;
                return;
            }
            OpenCall::ById(id) => {
                let open = opener.open_by_id(loading, id.clone(), restore_playback, is_current, cx);
                (id, open.await, None)
            }
            OpenCall::AfterSignIn(SignedInReset { library_id, shown_before, .. }) => {
                let open = opener.finish_reset_signed_in(
                    loading,
                    library_id.clone(),
                    restore_playback,
                    is_current,
                    cx,
                );
                (library_id, open.await, shown_before)
            }
        };
        cx.update(|_| drop(work));
        Self::opened(weak, library_id, outcome, shown_before, None, wanted, cx).await;
    }

    /// Shows what starting the app came to, unless a newer request replaced the start.
    async fn started(
        weak: WeakEntity<Self>,
        startup: LibraryStartup<Opened<H::Handle>>,
        wanted: Weak<()>,
        cx: &mut AsyncApp,
    ) {
        let is_current = || wanted.strong_count() != 0;
        let LibraryStartup { answer, not_removed } = startup;
        let (unfinished, error) = match answer {
            StartupAnswer::Library { library_id, opened } => {
                // The notice shows over a library that opened.
                let (over, without) = match &opened {
                    Outcome::Opened(..) => (not_removed, None),
                    _ => (None, not_removed),
                };
                weak.update_unless_released(cx, |root, cx| {
                    root.show_not_removed(without, is_current(), cx)
                });
                Self::opened(weak, library_id, opened, None, over, wanted, cx).await;
                return;
            }
            StartupAnswer::RemovalUnfinished(removal) => (Some(removal), None),
            StartupAnswer::LibrariesNotFound(error) => {
                // A listing that the host's end stopped is no failure.
                if !error.is_silent() {
                    log_failure("Find the device's libraries", &error);
                }
                (None, Some(error))
            }
            StartupAnswer::NoLibrary => (None, None),
            // The welcome lists the library with why it doesn't open.
            StartupAnswer::Unreadable { error, .. } => {
                log_failure("Read the first library", &error);
                (None, None)
            }
        };
        weak.update_unless_released(cx, |root, cx| {
            match unfinished {
                Some(removal) => root.record_unfinished_removal(Some(removal), cx),
                None => root.show_not_removed(not_removed, is_current(), cx),
            }
            if is_current() {
                match error {
                    Some(error) => root.show_list_failure(error, cx),
                    None => root.show_home(cx),
                }
            }
        });
    }

    /// Shows what opening the library `library_id` came to, unless a newer request replaced this
    /// one. `shown_before` is the failure that the screen showed as it asked for the open, and
    /// `not_removed` a removal that left its library on this computer.
    async fn opened(
        weak: WeakEntity<Self>,
        library_id: String,
        outcome: Opened<H::Handle>,
        shown_before: Option<LoadError>,
        not_removed: Option<BridgeUnfinishedRemoval>,
        wanted: Weak<()>,
        cx: &mut AsyncApp,
    ) {
        let background = cx.background_executor().clone();
        match outcome {
            Outcome::Opened(Ok(service), warning) => {
                let not_removed = not_removed.map(|removal| {
                    log_failure("Finish removing the library", &removal.error);
                    removal.error
                });
                let notices = warning.into_iter().chain(not_removed).collect();
                Self::publish(weak, service, notices, background, cx).await;
            }
            Outcome::Opened(Err(session), _) => {
                if let Err(error) = close_library(session.handle, &background, None).await {
                    log_failure("Close the library whose window ended", &error);
                }
            }
            Outcome::KeychainLocked => {
                weak.update_unless_released(cx, |root, cx| {
                    root.show_keychain_locked(library_id, cx)
                });
            }
            Outcome::Superseded => {}
            Outcome::Failed { error, cleanup } => {
                log_failure("Open the library", &error);
                if let Some(cleanup) = &cleanup {
                    log_failure("Close the library after its open failed", cleanup);
                }
                if wanted.strong_count() != 0 {
                    weak.update_unless_released(cx, |root, cx| {
                        root.show_open_failure(library_id, error, shown_before, cleanup, cx)
                    });
                }
            }
        }
    }

    /// Follows the work of the call that `loading` makes, which begins with `first`. `finishing`
    /// hears each work, and the window shows its screen until a newer request shows its own.
    fn follow_work(
        &mut self,
        loading: &LibraryLoading<H>,
        first: BridgeStartWork,
        finishing: Rc<Finishing>,
        wanted: Weak<()>,
        cx: &mut Context<Self>,
    ) -> FollowedWork {
        let progress = CallProgress {
            opening: Rc::new(loading.follow_opening(log_feed_failure, cx)),
            finishing: loading.follow_finishing(log_feed_failure, cx),
        };
        let work = loading.follow_work(first.clone(), log_feed_failure, cx);
        finishing.hear(&first);
        if wanted.strong_count() != 0 {
            self.show_work(first, &progress, cx);
        }
        let app: &mut App = cx;
        let heard = app.observe(&work, move |work, cx| finishing.hear(work.read(cx).now()));
        let shown = cx.observe(&work, move |root, work, cx| {
            if wanted.strong_count() != 0 {
                root.show_work(work.read(cx).now().clone(), &progress, cx);
            }
        });
        FollowedWork { _work: work, _heard: heard, _shown: shown }
    }

    /// Shows the screen of `work`, which core runs for the call of `progress`.
    fn show_work(
        &mut self,
        work: BridgeStartWork,
        progress: &CallProgress<H>,
        cx: &mut Context<Self>,
    ) {
        let screen = match work {
            BridgeStartWork::FindingLibraries => AppScreen::Loading(LoadingWork::FindingLibraries),
            BridgeStartWork::Opening => {
                let opening = progress.opening.clone();
                let view = GpuiProgressContainer::of_steps(
                    opening_title,
                    opening.steps(),
                    self.strings.clone(),
                    self.theme.clone(),
                    cx,
                );
                AppScreen::Loading(LoadingWork::Opening(ProgressScreen { view, _read: opening }))
            }
            BridgeStartWork::FinishingReset { from } => {
                let view = reset_progress(
                    &progress.finishing,
                    from,
                    self.theme.clone(),
                    self.strings.clone(),
                    self.presentations.clone(),
                    cx,
                )
                .expect("the finishing runs until the call answers");
                AppScreen::Loading(LoadingWork::Resetting(view))
            }
            BridgeStartWork::FinishingRestore { library_id } => {
                let finishing = RestoreFinishing::Running(progress.finishing.clone());
                AppScreen::RestoreUnfinished { library_id, finishing }
            }
        };
        self.set_screen(screen, cx);
    }

    /// Shows that a prepared library opens, which tells no steps.
    fn show_prepared_open(&mut self, cx: &mut Context<Self>) {
        let (strings, theme) = (self.strings.clone(), self.theme.clone());
        let view = GpuiProgressContainer::of_title(opening_title, strings, theme, cx);
        self.set_screen(AppScreen::Loading(LoadingWork::OpeningPrepared(view)), cx);
    }

    /// Shows the removal that left its library on this computer, which the app's start found: on
    /// the welcome, or in the window's alert once a newer request has replaced the start, whose
    /// library may take the welcome's place.
    fn show_not_removed(
        &mut self,
        removal: Option<BridgeUnfinishedRemoval>,
        is_current: bool,
        cx: &mut Context<Self>,
    ) {
        match removal {
            Some(removal) if !is_current => {
                log_failure("Finish removing the library", &removal.error);
                self.alert_failure(self.window.window_id(), &removal.error, None, cx);
            }
            removal => self.record_unfinished_removal(removal, cx),
        }
    }

    /// Shows why this device's libraries could not be listed.
    fn show_list_failure(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        self.set_load_error(LoadError::list(error), cx);
        self.show_home(cx);
    }

    /// Shows why an open failed. A reset or a restore that core could not finish takes the
    /// window. Any other failure shows over the open library, which stays on screen, or on the
    /// welcome when none is open.
    fn show_open_failure(
        &mut self,
        id: String,
        error: BridgeOpenError,
        shown_before: Option<LoadError>,
        cleanup: Option<BridgeError>,
        cx: &mut Context<Self>,
    ) {
        let error = match error {
            BridgeOpenError::ResetUnfinished { from, error } => {
                // A cancelled sign-in makes no `LoadError`, so the screen shows what it did before.
                let failed = LoadError::reset(id.clone(), from.clone(), *error);
                self.set_load_error(failed.or(shown_before), cx);
                let prompt = ResetPrompt { from, reason: ResetReason::Unfinished };
                self.set_screen(AppScreen::ResetRequired { library_id: id, prompt }, cx);
                return;
            }
            BridgeOpenError::RestoreUnfinished { error } => {
                let finishing = RestoreFinishing::Stopped(error);
                self.set_screen(AppScreen::RestoreUnfinished { library_id: id, finishing }, cx);
                return;
            }
            error => error,
        };
        // Cancellation and shutdown are no failure to report: after one of them ends the settings
        // read, only a failed close is left.
        let load = LoadError::open(id.clone(), error);
        if self.lifecycle.service.is_some() {
            let failed =
                load.or_else(|| LoadError::open(id, BridgeOpenError::Failed { error: cleanup? }));
            self.set_load_error(failed, cx);
            self.set_screen(AppScreen::Home, cx);
            return;
        }
        if let Some(cleanup) = cleanup {
            self.report_close_failure(&cleanup, cx);
        }
        match load {
            Some(load) if load.action == Some(LoadAction::FinishDeletion) => {
                let removal = BridgeUnfinishedRemoval {
                    error: load.error,
                    files_remain: false,
                    can_retry: false,
                };
                self.record_unfinished_removal(Some(removal), cx);
            }
            load => self.set_load_error(load, cx),
        }
        self.set_screen(AppScreen::Home, cx);
    }

    /// The service of an opened library, or the session itself when its window has gone.
    fn make_service(
        weak: &WeakEntity<Self>,
        unanswered: UnansweredCount,
        sorts: BrowseSortPreferences,
        pick_path: PickPath,
        session: LibrarySession<H::Handle>,
        cx: &mut App,
    ) -> Result<AppService<H::Handle>, Box<LibrarySession<H::Handle>>> {
        match weak.upgrade() {
            Some(root) => Ok(root.update(cx, |root, cx| {
                AppService::new(session, sorts, pick_path, root, unanswered, cx)
            })),
            None => Err(Box::new(session)),
        }
    }

    /// Shows the opened library, with `notices` over it, then closes the one it replaces.
    async fn publish(
        weak: WeakEntity<Self>,
        service: AppService<H::Handle>,
        notices: Vec<BridgeError>,
        background: BackgroundExecutor,
        cx: &mut AsyncApp,
    ) {
        let mut open = Some(service);
        let replaced = weak.update(cx, |root, cx| {
            let mut service = open.take().expect("one open result");
            for notice in &notices {
                let window = root.window.window_id();
                service.show_error(window, notice, None, &root.strings, cx);
            }
            let mut replaced = root.lifecycle.service.take();
            let released = replaced.as_mut().and_then(|old| old.release_media(cx));
            if released.is_none() {
                service.open_media(root, cx);
            }
            let closing = replaced.map(|old| old.close(background.clone(), None, cx));
            let library_id = service.shared().library_id(cx).to_owned();
            let copy_reset_wait = root.wait_for_copy_reset(&service, cx);
            service.keep_copy_reset_wait(copy_reset_wait);
            root.lifecycle.service = Some(service);
            root.library_changed(cx);
            root.set_screen(AppScreen::Home, cx);
            root.show_copy_reset_notice(&library_id, cx);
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
            weak.update_unless_released(cx, |root, cx| {
                if let Some(mut service) = root.lifecycle.service.take() {
                    service.open_media(root, cx);
                    root.lifecycle.service = Some(service);
                }
            });
        }
        let Some(closing) = closing else { return };
        if let Err(error) = closing.await {
            log_failure("Close the replaced library", &error);
            weak.update_unless_released(cx, |root, cx| {
                let title =
                    text!(root.strings.read(cx), Core, "ui.load_error.replaced_close.title")
                        .into_owned();
                if let Some(service) = &root.lifecycle.service {
                    let window = root.window.window_id();
                    service.show_error(window, &error, Some(title), &root.strings, cx);
                }
            });
        }
    }
}
