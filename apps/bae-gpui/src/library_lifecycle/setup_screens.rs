//! What the welcome screen and the reset screens ask the window for, and the resets it runs.

use std::rc::Weak;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeError, BridgeStoredAt};
use bae_gpui_bae_kit_services::{
    BootstrapFinished, BootstrapOutcome, BootstrapRun, LibraryBootstrap, LibraryBootstrapHost,
    LibrarySetup, ResetLibrary,
};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    load_error::{LoadError, LoadStep},
};
use bae_gpui_welcome_screen::{
    reset_progress, GpuiWelcome, GpuiWelcomeContext, LibraryRestore, ResetCause, ResetChoice,
    ResetPrompt, ResetReason, WelcomeEvent,
};
use gpui::{AppContext, AsyncApp, Context, Entity, Subscription, WeakEntity};

use super::{log_feed_failure, HostServices, LibraryRequest};
use crate::{
    app_screen::{AppScreen, LoadingWork},
    diagnostics::log_failure,
    RootView,
};

/// A reset running: what runs it, and where its answer arrives.
pub(super) struct RunningReset<H: LibraryBootstrapHost> {
    _bootstrap: Entity<LibraryBootstrap<H>>,
    _finished: Subscription,
    answer: async_channel::Receiver<ResetAnswer<H>>,
}

type ResetAnswer<H> = Result<BootstrapOutcome<<H as LibrarySetup>::Prepared>, BridgeError>;

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RunningReset<H> {
    /// Waits for the answer of `reset`, and gives it to `root` unless a newer request replaced
    /// this one.
    pub(super) async fn finish(
        self,
        reset: ResetLibrary,
        offered: ResetPrompt,
        shown_before: Option<LoadError>,
        root: WeakEntity<RootView<H>>,
        wanted: Weak<()>,
        cx: &mut AsyncApp,
    ) {
        let Ok(answer) = self.answer.recv().await else { return };
        // A newer request may have replaced a reset that failed, which only this records.
        if let Err(error) = &answer {
            log_failure("Reset the library on this computer", error);
        }
        if wanted.strong_count() != 0 {
            root.update_unless_released(cx, |root, cx| {
                root.reset_finished(reset, offered, shown_before, answer, cx)
            });
        }
    }
}

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// The welcome screen over the running library host, none before it runs.
    pub(super) fn make_welcome(
        &self,
        restore: Option<LibraryRestore>,
        open_library: Option<String>,
        cx: &mut Context<Self>,
    ) -> Option<(Entity<GpuiWelcome<H>>, Subscription)> {
        let services = self.lifecycle.services.as_ref()?;
        let context = GpuiWelcomeContext {
            listings: services.library_listing.clone(),
            launch_problems: services.launch_problems.clone(),
            computer: services.computer.clone(),
            load_error: self.lifecycle.load_error.read(cx).clone(),
            restore,
            open_library,
            feed_failed: log_feed_failure,
            theme: self.theme.clone(),
            strings: self.strings.clone(),
            stack: self.presentations.clone(),
        };
        let (wiring, removals) = (services.wiring.clone(), services.library_removals.clone());
        let welcome = cx.new(|cx| GpuiWelcome::new(wiring, removals, context, cx));
        let events = cx.subscribe(&welcome, |root, _, event, cx| root.welcome_asked(event, cx));
        Some((welcome, events))
    }

    pub(super) fn welcome_asked(
        &mut self,
        event: &WelcomeEvent<H::Prepared>,
        cx: &mut Context<Self>,
    ) {
        // What the person asks on the welcome replaces why the last request failed.
        self.set_load_error(None, cx);
        match event {
            WelcomeEvent::Open(id) => self.request(LibraryRequest::Open(id.clone()), cx),
            WelcomeEvent::Created(prepared, warning) => self
                .open_prepared_library(prepared.clone(), warning.clone(), cx)
                .expect("the welcome screen shows over a running library host"),
            WelcomeEvent::Reset(id, from) => {
                let reason = ResetReason::Offered(ResetCause::Damaged);
                let prompt = ResetPrompt { from: from.clone(), reason };
                let library_id = id.clone();
                self.set_screen(AppScreen::ResetRequired { library_id, prompt }, cx);
            }
            WelcomeEvent::FinishReset(id, from) => self.finish_reset(id.clone(), from.clone(), cx),
            WelcomeEvent::FinishRestore(id) => self.finish_restore(id.clone(), cx),
            WelcomeEvent::Left => {
                self.stop_closing_window(cx);
                match &self.screen {
                    // The person left the restore that closed the library, which opens again.
                    AppScreen::RestoreRequired { library_id, .. } => {
                        self.request(LibraryRequest::Open(library_id.clone()), cx)
                    }
                    _ => self.show_home(cx),
                }
            }
            WelcomeEvent::Retry(load) => match &load.step {
                LoadStep::List => self.request(LibraryRequest::Discover, cx),
                LoadStep::Open { library_id } => {
                    self.request(LibraryRequest::Open(library_id.clone()), cx)
                }
                LoadStep::Reset { .. } => unreachable!("no reset runs from the welcome screen"),
                LoadStep::DevReset => unreachable!("a failed dev reset offers no retry"),
            },
        }
    }

    /// Finishes a reset of a library's copy on this computer that stopped partway, which loads the
    /// library from `from`.
    pub(super) fn finish_reset(
        &mut self,
        library_id: String,
        from: BridgeStoredAt,
        cx: &mut Context<Self>,
    ) {
        let reset = ResetLibrary::Resume { library_id };
        let prompt = ResetPrompt { from, reason: ResetReason::Unfinished };
        self.perform(LibraryRequest::Reset(reset, prompt, None), None, cx)
    }

    /// Finishes a restore of a library's copy on this computer that stopped partway, on the screen
    /// that finishes it, which begins at once.
    pub(super) fn finish_restore(&mut self, library_id: String, cx: &mut Context<Self>) {
        self.set_load_error(None, cx);
        self.set_screen(AppScreen::RestoreUnfinished { library_id }, cx);
    }

    /// Leaves a screen that offers a recovery for the welcome, without what failed on it.
    pub(super) fn leave_for_welcome(&mut self, cx: &mut Context<Self>) {
        self.set_load_error(None, cx);
        self.stop_closing_window(cx);
        self.show_home(cx);
    }

    /// What the person chose on the reset screen for `library_id`.
    pub(crate) fn reset_chosen(
        &mut self,
        library_id: &str,
        prompt: ResetPrompt,
        choice: ResetChoice,
        cx: &mut Context<Self>,
    ) {
        let library_id = library_id.to_owned();
        let reset = match (choice, prompt.reason) {
            (ResetChoice::Leave, _) => {
                self.leave_for_welcome(cx);
                return;
            }
            (ResetChoice::SignIn, ResetReason::Offered(_)) => {
                ResetLibrary::ConfirmSignedIn { library_id, device_name: self.reset_device_name() }
            }
            (ResetChoice::SignIn, ResetReason::Unfinished) => {
                ResetLibrary::ResumeSignedIn { library_id }
            }
            (ResetChoice::Reset, ResetReason::Offered(_)) => {
                ResetLibrary::Confirm { library_id, device_name: self.reset_device_name() }
            }
            (ResetChoice::Reset, ResetReason::Unfinished) => ResetLibrary::Resume { library_id },
        };
        // Read before the request clears it.
        let shown_before = self.lifecycle.load_error.read(cx).clone();
        self.request(LibraryRequest::Reset(reset, prompt, shown_before), cx);
    }

    /// The name of this computer, which a confirmed reset sends.
    pub(super) fn reset_device_name(&self) -> String {
        let services = self.lifecycle.services.as_ref().expect("a reset runs on the host");
        services.computer.name.clone()
    }

    /// Runs `reset`, which loads the library from `from`, and shows its steps.
    pub(super) fn start_reset(
        &mut self,
        services: &HostServices<H>,
        reset: ResetLibrary,
        from: BridgeStoredAt,
        cx: &mut Context<Self>,
    ) -> RunningReset<H> {
        let bootstrap = cx.new(|_| LibraryBootstrap::<H>::default());
        let (answered, answer) = async_channel::bounded(1);
        let finished = cx.subscribe(&bootstrap, move |_, bootstrap, _: &BootstrapFinished, cx| {
            let outcome = bootstrap
                .update(cx, |bootstrap, _| bootstrap.take_answer())
                .expect("a finished reset has an answer");
            // A newer request leaves nothing waiting for the answer.
            drop(answered.try_send(outcome));
        });
        bootstrap.update(cx, |bootstrap, cx| {
            bootstrap.start(
                services.host.clone(),
                BootstrapRun::Reset(reset),
                services.wiring.reporter().clone(),
                services.wiring.unanswered(),
                log_feed_failure,
                cx,
            )
        });
        let view = reset_progress(
            &bootstrap,
            from,
            self.theme.clone(),
            self.strings.clone(),
            self.presentations.clone(),
            cx,
        )
        .expect("a reset that started runs");
        self.set_screen(AppScreen::Loading(LoadingWork::Resetting(view)), cx);
        RunningReset { _bootstrap: bootstrap, _finished: finished, answer }
    }

    /// Opens what `reset` made, or returns to the screen that `offered` it: with why it failed,
    /// or, when its sign-in was cancelled, with `shown_before`.
    fn reset_finished(
        &mut self,
        reset: ResetLibrary,
        offered: ResetPrompt,
        shown_before: Option<LoadError>,
        answer: ResetAnswer<H>,
        cx: &mut Context<Self>,
    ) {
        let error = match answer {
            Ok(BootstrapOutcome::Prepared { library, warning }) => {
                self.copy_reset_finished(reset.library_id());
                self.open_prepared_library(library, warning, cx)
                    .expect("a reset runs over a running library host");
                return;
            }
            Ok(
                BootstrapOutcome::Declined
                | BootstrapOutcome::JoinRequestSent
                | BootstrapOutcome::CallUnderWay { .. }
                | BootstrapOutcome::SavedCodeRemoved,
            ) => {
                let detail = "A reset answered without a library";
                self.reporter.bug_reports().report("Reset the library on this computer", detail);
                BridgeError::internal(detail)
            }
            Err(error) => error,
        };
        let library_id = reset.library_id().to_owned();
        // A cancellation makes no `LoadError`, so the screen shows what it did before.
        let failed = LoadError::reset(library_id.clone(), offered.from.clone(), error);
        self.set_load_error(failed.or(shown_before), cx);
        self.set_screen(AppScreen::ResetRequired { library_id, prompt: offered }, cx);
    }
}
