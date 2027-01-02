use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails, code_as_entered, code_in_groups, BridgeCodeInfo,
    BridgeCodeMetadata, BridgeCodeS3Key, BridgeError, BridgeErrorCategory, BridgeInviteInfo,
    BridgeS3Credentials, BridgeStorageFailure, CancellableTaskSlot,
};
use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    unless_released::UpdateUnlessReleased,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Entity, EventEmitter, Subscription};

use crate::{
    BootstrapOutcome, BootstrapRun, JoinLibrary, LibraryBootstrap, LibraryBootstrapHost,
    RestoreLibrary, UnfinishedSetup,
};

pub enum CodeTarget {
    Add,
    RestoreOver(String),
}

#[derive(Clone, Copy)]
pub enum CodeAction {
    Restore,
    Pair,
}

pub enum CodeStep {
    Entering,
    Checking,
    S3Key(CodeAction),
    Name(BridgeInviteInfo),
    /// The restore, join or pairing that runs.
    Running(RunningCode),
    InviteEnded(BridgeInviteInfo),
    PairingEnded,
    Damaged(String),
    Ready,
}

/// What a running code does.
pub enum RunningCode {
    Invite(BridgeInviteInfo),
    Pairing,
    Restore,
}

/// What the last setup went on from, which starts it again.
#[derive(Clone)]
enum Attempt {
    /// The typed code.
    Code,
    /// The typed invite, with the person's name.
    Invite { invite: BridgeInviteInfo, name: String },
    /// A join that this computer has under way, of this library.
    Join(String),
    /// A restore that this computer has under way, of this library.
    Restore(String),
    /// The finishing of a restore over this computer's copy, which the app's open of the library
    /// runs.
    Finishing,
}

/// The library a finished setup made, which the form emits once.
pub struct PreparedSetup<P> {
    pub library: Arc<P>,
    pub warning: Option<BridgeError>,
}

/// The person asks for the library to be opened again, which finishes its restore from what core
/// kept.
pub struct FinishAgain;

pub struct BootstrapCodeForm<H: LibraryBootstrapHost> {
    host: Arc<H>,
    device_name: String,
    bootstrap: Entity<LibraryBootstrap<H>>,
    reporter: BugReports,
    unanswered: UnansweredCount,
    report_error: Rc<dyn Fn(BridgeError)>,
    _completion: Subscription,
    routing: CancellableTaskSlot,
    target: CodeTarget,
    code: String,
    step: CodeStep,
    error: Option<BridgeError>,
    attempt: Option<Attempt>,
    /// The invite of the join this device had under way, until a code is typed over it.
    resumed_join: Option<BridgeInviteInfo>,
}

impl<H: LibraryBootstrapHost> EventEmitter<PreparedSetup<H::Prepared>> for BootstrapCodeForm<H> {}
impl<H: LibraryBootstrapHost> EventEmitter<FinishAgain> for BootstrapCodeForm<H> {}

impl<H: LibraryBootstrapHost> BootstrapCodeForm<H> {
    pub fn new(
        host: Arc<H>,
        bootstrap: Entity<LibraryBootstrap<H>>,
        target: CodeTarget,
        device_name: String,
        reporter: BugReports,
        unanswered: UnansweredCount,
        report_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let completion = cx.subscribe(&bootstrap, |form, bootstrap, _, cx| {
            if let Some(answer) = bootstrap.update(cx, |model, _| model.take_answer()) {
                form.finish(answer, cx);
            }
        });
        Self {
            host,
            device_name,
            bootstrap,
            target,
            reporter,
            unanswered,
            report_error: Rc::new(report_error),
            _completion: completion,
            routing: CancellableTaskSlot::default(),
            code: String::new(),
            step: CodeStep::Entering,
            error: None,
            attempt: None,
            resumed_join: None,
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn step(&self) -> &CodeStep {
        &self.step
    }

    pub fn error(&self) -> Option<&BridgeError> {
        self.error.as_ref()
    }

    /// Whether the last setup stopped because the computer that keeps the library did not answer.
    pub fn unreached(&self) -> bool {
        let category = match &self.error {
            Some(BridgeError::Diagnostic { category, .. }) => category,
            Some(_) | None => return false,
        };
        let failure = BridgeStorageFailure::ComputerNotReached;
        *category == BridgeErrorCategory::Storage { failure }
    }

    /// The invite of a join this device resumed, which failed or was stopped.
    pub fn resumed_join(&self) -> Option<&BridgeInviteInfo> {
        self.resumed_join.as_ref()
    }

    /// Whether a setup runs or has made its library, which no edit or new start changes.
    fn is_under_way(&self) -> bool {
        matches!(self.step, CodeStep::Running(_) | CodeStep::Ready)
    }

    pub fn can_continue(&self) -> bool {
        matches!(self.step, CodeStep::Entering) && !code_as_entered(self.code.clone()).is_empty()
    }

    pub fn edit(&mut self, code: String, cx: &mut Context<Self>) {
        if !self.is_under_way() {
            self.code = code_in_groups(code);
            self.resumed_join = None;
            self.clear_reading(cx);
        }
    }

    pub fn clear_reading(&mut self, cx: &mut Context<Self>) {
        if !self.is_under_way() {
            self.routing.cancel();
            self.error = None;
            self.step = CodeStep::Entering;
            cx.notify();
        }
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.can_continue() {
            return false;
        }
        self.decode(cx)
    }

    pub fn accept_scan(&mut self, code: String, cx: &mut Context<Self>) -> bool {
        if self.is_under_way() {
            return false;
        }
        self.edit(code, cx);
        self.submit(cx)
    }

    pub fn submit_key(&mut self, credentials: BridgeS3Credentials, cx: &mut Context<Self>) {
        let CodeStep::S3Key(action) = self.step else { return };
        if credentials.access_key_id.trim().is_empty() || credentials.secret_access_key.is_empty() {
            return;
        }
        self.start_device(action, Some(credentials), cx);
    }

    pub fn submit_name(&mut self, name: &str, cx: &mut Context<Self>) {
        let CodeStep::Name(invite) = &self.step else { return };
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        self.start_invite(invite.clone(), name.to_owned(), cx);
    }

    fn start_invite(&mut self, invite: BridgeInviteInfo, name: String, cx: &mut Context<Self>) {
        let run = BootstrapRun::Join(JoinLibrary::Invite {
            code: code_as_entered(self.code.clone()),
            name: name.clone(),
            device_name: self.device_name.clone(),
        });
        let attempt = Attempt::Invite { invite: invite.clone(), name };
        self.start(run, RunningCode::Invite(invite), attempt, cx);
    }

    /// Shows the finishing of the restore that this form's bootstrap follows.
    pub fn show_finishing(&mut self, cx: &mut Context<Self>) {
        self.step = CodeStep::Running(RunningCode::Restore);
        cx.notify();
    }

    /// Shows why finishing the restore stopped, which trying again goes on with.
    pub fn show_stopped_finishing(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        self.attempt = Some(Attempt::Finishing);
        if !error.is_silent() {
            self.show_error(error, cx);
        }
    }

    /// Go on with whatever this computer has unfinished, as bae starts.
    pub fn resume_unfinished(&mut self, cx: &mut Context<Self>) {
        if !self.is_under_way() {
            self.go_on_with_setup(None, |form, _| form.step = CodeStep::Entering, cx);
        }
    }

    /// The button on Enter code: start the setup that did not reach the library's computer again,
    /// go on with the resumed join while nothing is typed over it, and submit the code otherwise.
    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        if self.unreached() {
            self.try_again(cx);
            return;
        }
        match &self.resumed_join {
            Some(invite) if self.code.is_empty() => {
                let library_id = invite.metadata.library_id.clone();
                self.resume_join(library_id, cx);
            }
            Some(_) | None => {
                self.submit(cx);
            }
        }
    }

    fn resume_join(&mut self, library_id: String, cx: &mut Context<Self>) {
        if self.is_under_way() {
            return;
        }
        let gone = |form: &mut Self, _: &mut Context<Self>| {
            tracing::warn!("The resumed join is no longer on this computer");
            form.resumed_join = None;
            form.step = CodeStep::Entering;
        };
        self.go_on_with_join(library_id, gone, cx);
    }

    /// Go on with the setup of `library_id`, the restore that ran here.
    fn resume_restore(&mut self, library_id: String, cx: &mut Context<Self>) {
        if self.is_under_way() {
            return;
        }
        let gone = |form: &mut Self, _: &mut Context<Self>| {
            tracing::warn!("The resumed restore is no longer on this computer");
            form.step = CodeStep::Entering;
        };
        self.go_on_with_setup(Some(library_id), gone, cx);
    }

    /// Start the last setup again, from what it went on from.
    fn try_again(&mut self, cx: &mut Context<Self>) {
        match self.attempt.clone() {
            Some(Attempt::Invite { invite, name }) => self.start_invite(invite, name, cx),
            Some(Attempt::Join(library_id)) => self.resume_join(library_id, cx),
            Some(Attempt::Restore(library_id)) => self.resume_restore(library_id, cx),
            Some(Attempt::Finishing) => cx.emit(FinishAgain),
            Some(Attempt::Code) | None => {
                self.submit(cx);
            }
        }
    }

    pub fn confirm_discard(&mut self, cx: &mut Context<Self>) {
        let CodeStep::Damaged(library_id) = &self.step else { return };
        let id = library_id.clone();
        let discard = self.host.clone().discard_unfinished_installation(id.clone());
        let mut command = self.unanswered.command();
        self.step = CodeStep::Checking;
        self.routing.replace(|| {
            cx.spawn(async move |form, cx| {
                let answer = command.run(discard).await;
                form.update_unless_released(cx, |form, cx| match answer {
                    Ok(()) => form.resume_unfinished(cx),
                    Err(error) => {
                        form.step = CodeStep::Damaged(id);
                        form.error = Some(error);
                        cx.notify();
                    }
                });
                drop(command);
            })
        });
        cx.notify();
    }

    pub fn acknowledge_end(&mut self, cx: &mut Context<Self>) {
        if matches!(self.step, CodeStep::InviteEnded(_) | CodeStep::PairingEnded) {
            self.edit(String::new(), cx);
        }
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.bootstrap.update(cx, |bootstrap, _| bootstrap.cancel());
    }

    fn decode(&mut self, cx: &mut Context<Self>) -> bool {
        let code = code_as_entered(self.code.clone());
        let info = match self.host.decode(code) {
            Ok(info) => info,
            Err(error) => {
                self.show_error(error, cx);
                return false;
            }
        };
        match (&self.target, info) {
            (_, BridgeCodeInfo::Restore { metadata }) => {
                self.route_device(CodeAction::Restore, metadata, cx)
            }
            (CodeTarget::RestoreOver(_), BridgeCodeInfo::Pairing { metadata }) => {
                self.route_device(CodeAction::Restore, metadata, cx);
            }
            (CodeTarget::RestoreOver(_), BridgeCodeInfo::Invite { invite }) => {
                self.route_device(CodeAction::Restore, invite.metadata, cx);
            }
            (CodeTarget::Add, BridgeCodeInfo::Pairing { metadata }) => {
                self.route_device(CodeAction::Pair, metadata, cx)
            }
            (CodeTarget::Add, BridgeCodeInfo::Invite { invite }) => {
                let lookup =
                    self.host.clone().unfinished_join_for(invite.metadata.library_id.clone());
                self.check(
                    lookup,
                    move |form, join, cx| {
                        if let Some(join) = join {
                            form.start_join(join, cx);
                        } else {
                            form.step = CodeStep::Name(invite);
                        }
                    },
                    cx,
                );
            }
        }
        true
    }

    fn route_device(
        &mut self,
        action: CodeAction,
        metadata: BridgeCodeMetadata,
        cx: &mut Context<Self>,
    ) {
        if metadata.s3_key == BridgeCodeS3Key::Typed {
            self.step = CodeStep::S3Key(action);
            cx.notify();
        } else {
            self.start_device(action, None, cx);
        }
    }

    fn start_device(
        &mut self,
        action: CodeAction,
        credentials: Option<BridgeS3Credentials>,
        cx: &mut Context<Self>,
    ) {
        let code = code_as_entered(self.code.clone());
        let device_name = self.device_name.clone();
        let (run, running) = match (action, &self.target) {
            (CodeAction::Pair, _) => (
                BootstrapRun::Join(JoinLibrary::Pairing { code, credentials, device_name }),
                RunningCode::Pairing,
            ),
            (CodeAction::Restore, CodeTarget::Add) => (
                BootstrapRun::Restore(RestoreLibrary::Code { code, credentials, device_name }),
                RunningCode::Restore,
            ),
            (CodeAction::Restore, CodeTarget::RestoreOver(id)) => (
                BootstrapRun::Restore(RestoreLibrary::Replace {
                    library_id: id.clone(),
                    code,
                    credentials,
                    device_name,
                    opening: self.host.clone().opening(),
                }),
                RunningCode::Restore,
            ),
        };
        self.start(run, running, Attempt::Code, cx);
    }

    /// Go on with the setup core answers is unfinished, of the library `library_id` when one is
    /// named, and run `none` when it answers none.
    fn go_on_with_setup(
        &mut self,
        library_id: Option<String>,
        none: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let lookup = self.host.clone().unfinished_setup(library_id);
        self.check(
            lookup,
            move |form, unfinished, cx| match unfinished {
                Some(UnfinishedSetup::Join(join)) => form.start_join(join, cx),
                Some(UnfinishedSetup::Restore(restore)) => {
                    let attempt = Attempt::Restore(H::restore_info(&restore).library_id);
                    let run = BootstrapRun::Restore(RestoreLibrary::Resume(restore));
                    form.start(run, RunningCode::Restore, attempt, cx);
                }
                None => none(form, cx),
            },
            cx,
        );
    }

    /// Go on with the join of the library `library_id`, and run `none` when it has none.
    fn go_on_with_join(
        &mut self,
        library_id: String,
        none: fn(&mut Self, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let lookup = self.host.clone().unfinished_join_for(library_id);
        self.check(
            lookup,
            move |form, join, cx| match join {
                Some(join) => form.start_join(join, cx),
                None => none(form, cx),
            },
            cx,
        );
    }

    fn start_join(&mut self, join: H::Join, cx: &mut Context<Self>) {
        let invite = H::join_info(&join);
        self.resumed_join = Some(invite.clone());
        let attempt = Attempt::Join(invite.metadata.library_id.clone());
        let run = BootstrapRun::Join(JoinLibrary::Resume(join));
        self.start(run, RunningCode::Invite(invite), attempt, cx);
    }

    fn start(
        &mut self,
        run: BootstrapRun<H>,
        running: RunningCode,
        attempt: Attempt,
        cx: &mut Context<Self>,
    ) {
        if self.is_under_way() {
            return;
        }
        self.error = None;
        self.attempt = Some(attempt);
        self.step = CodeStep::Running(running);
        let report = self.report_error.clone();
        self.bootstrap.update(cx, |bootstrap, cx| {
            bootstrap.start(
                self.host.clone(),
                run,
                self.reporter.clone(),
                &self.unanswered,
                move |error| report(error),
                cx,
            );
        });
        cx.notify();
    }

    fn finish(
        &mut self,
        answer: Result<BootstrapOutcome<H::Prepared>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        let running = match std::mem::replace(&mut self.step, CodeStep::Entering) {
            CodeStep::Running(running) => running,
            step => {
                self.step = step;
                return;
            }
        };
        self.step = match answer {
            Ok(BootstrapOutcome::Prepared { library, warning }) => {
                cx.emit(PreparedSetup { library, warning });
                CodeStep::Ready
            }
            Ok(BootstrapOutcome::Declined) => match running {
                RunningCode::Invite(invite) => CodeStep::InviteEnded(invite),
                RunningCode::Pairing => CodeStep::PairingEnded,
                RunningCode::Restore => {
                    self.report_broken_promise("A restore returned a declined result", cx);
                    return;
                }
            },
            // The installation is kept, so go on with it: a sent request leaves a join.
            Ok(BootstrapOutcome::JoinRequestSent) => {
                let RunningCode::Invite(invite) = running else {
                    self.report_broken_promise("Only an invite's join sends a join request", cx);
                    return;
                };
                let missing = |form: &mut Self, cx: &mut Context<Self>| {
                    form.report_broken_promise("The sent request left no unfinished join", cx)
                };
                self.go_on_with_join(invite.metadata.library_id, missing, cx);
                return;
            }
            Ok(BootstrapOutcome::CallUnderWay { library_id }) => {
                let missing = |form: &mut Self, cx: &mut Context<Self>| {
                    form.report_broken_promise(
                        "The call under way is no unfinished join or restore",
                        cx,
                    )
                };
                self.go_on_with_setup(Some(library_id), missing, cx);
                return;
            }
            Ok(BootstrapOutcome::SavedCodeRemoved) => {
                self.report_broken_promise("Library setup returned a saved-code result", cx);
                return;
            }
            Err(error) if error.is_silent() => CodeStep::Entering,
            Err(error) => {
                self.show_error(error, cx);
                return;
            }
        };
        cx.notify();
    }

    fn check<T: 'static>(
        &mut self,
        read: impl Future<Output = Result<T, BridgeError>> + 'static,
        apply: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.step = CodeStep::Checking;
        self.error = None;
        let mut command = self.unanswered.command();
        self.routing.replace(|| {
            cx.spawn(async move |form, cx| {
                let answer = command.run(read).await;
                form.update_unless_released(cx, |form, cx| {
                    match answer {
                        Ok(value) => apply(form, value, cx),
                        Err(error) if error.is_silent() => form.step = CodeStep::Entering,
                        Err(error) => form.show_error(error, cx),
                    }
                    cx.notify();
                });
                drop(command);
            })
        });
        cx.notify();
    }

    /// Core answered what it promises it never answers: report the bug and show it.
    fn report_broken_promise(&mut self, bug: impl Into<AppBug>, cx: &mut Context<Self>) {
        let bug = bug.into();
        let error = BridgeError::internal(&bug);
        self.reporter.report("Set up a library", bug);
        self.show_error(error, cx);
    }

    fn show_error(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        self.step = match error.unreadable_installation_library_id() {
            Some(id) => {
                error.log_failure("Could not read an unfinished join or restore");
                CodeStep::Damaged(id.to_owned())
            }
            None => CodeStep::Entering,
        };
        self.error = Some(error);
        cx.notify();
    }
}
