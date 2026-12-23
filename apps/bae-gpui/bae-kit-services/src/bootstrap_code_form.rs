use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    available_cloud_providers, bridge_words::BridgeErrorDetails, code_as_entered, code_in_groups,
    BridgeCloudProvider, BridgeCodeInfo, BridgeCodeMetadata, BridgeError, BridgeErrorCategory,
    BridgeInviteInfo, BridgeS3Credentials, BridgeStorageFailure, BugReporter, CancellableTaskSlot,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Entity, Subscription};

use crate::{
    BootstrapOutcome, BootstrapRun, JoinLibrary, LibraryBootstrap, LibraryBootstrapHost,
    RestoreLibrary,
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
    JoinRequestSent,
    CallUnderWay,
    Damaged(String),
    Ready,
}

/// What a running code does.
pub enum RunningCode {
    Invite(BridgeInviteInfo),
    Pairing,
    Restore,
}

#[derive(Clone, Copy)]
enum PendingInstallation {
    JoinRequestSent,
    CallUnderWay,
}

impl PendingInstallation {
    fn step(self) -> CodeStep {
        match self {
            Self::JoinRequestSent => CodeStep::JoinRequestSent,
            Self::CallUnderWay => CodeStep::CallUnderWay,
        }
    }
}

enum Unfinished<J, R> {
    Join(J),
    Restore(R),
}

pub struct PreparedSetup<P> {
    pub library: Arc<P>,
    pub warning: Option<BridgeError>,
}

pub struct BootstrapCodeForm<H: LibraryBootstrapHost> {
    host: Arc<H>,
    device_name: String,
    bootstrap: Entity<LibraryBootstrap<H>>,
    reporter: Arc<dyn BugReporter>,
    unanswered: UnansweredCount,
    report_error: Rc<dyn Fn(BridgeError)>,
    _completion: Subscription,
    routing: CancellableTaskSlot,
    target: CodeTarget,
    code: String,
    step: CodeStep,
    error: Option<BridgeError>,
    /// The invite of the join this device had under way, until a code is typed over it.
    resumed_join: Option<BridgeInviteInfo>,
    ready: Option<PreparedSetup<H::Prepared>>,
    resumed: bool,
}

impl<H: LibraryBootstrapHost> BootstrapCodeForm<H> {
    pub fn new(
        host: Arc<H>,
        bootstrap: Entity<LibraryBootstrap<H>>,
        target: CodeTarget,
        device_name: String,
        reporter: Arc<dyn BugReporter>,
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
            resumed_join: None,
            ready: None,
            resumed: false,
        }
    }

    /// The setup this form runs, whose steps and status its screen follows.
    pub fn bootstrap(&self) -> &Entity<LibraryBootstrap<H>> {
        &self.bootstrap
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

    /// The invite of a join this device resumed, which failed or was stopped.
    pub fn resumed_join(&self) -> Option<&BridgeInviteInfo> {
        self.resumed_join.as_ref()
    }

    fn is_running(&self) -> bool {
        matches!(self.step, CodeStep::Running(_))
    }

    pub fn can_continue(&self) -> bool {
        matches!(self.step, CodeStep::Entering) && !code_as_entered(self.code.clone()).is_empty()
    }

    pub fn edit(&mut self, code: String, cx: &mut Context<Self>) {
        if !self.is_running() && self.ready.is_none() {
            self.code = code_in_groups(code);
            self.resumed_join = None;
            self.clear_reading(cx);
        }
    }

    pub fn clear_reading(&mut self, cx: &mut Context<Self>) {
        if !self.is_running() && self.ready.is_none() {
            self.routing.cancel();
            self.error = None;
            self.step = CodeStep::Entering;
            self.resumed = false;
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
        if self.is_running() || self.ready.is_some() {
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
        let run = BootstrapRun::Join(JoinLibrary::Invite {
            code: code_as_entered(self.code.clone()),
            name: name.to_owned(),
            device_name: self.device_name.clone(),
        });
        self.start(run, RunningCode::Invite(invite.clone()), cx);
    }

    pub fn resume_replacement(&mut self, cx: &mut Context<Self>) {
        let CodeTarget::RestoreOver(library_id) = &self.target else { return };
        let run = BootstrapRun::Restore(RestoreLibrary::ResumeReplacement {
            library_id: library_id.clone(),
        });
        self.start(run, RunningCode::Restore, cx);
    }

    pub fn resume_unfinished(&mut self, cx: &mut Context<Self>) {
        if !self.is_running() && self.ready.is_none() {
            self.find_unfinished(None, cx);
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
                drop(form.update(cx, |form, cx| match answer {
                    Ok(()) => form.resume_unfinished(cx),
                    Err(error) => {
                        form.step = CodeStep::Damaged(id);
                        form.error = Some(error);
                        cx.notify();
                    }
                }));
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

    pub fn set_waiting_screen_shown(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.bootstrap.update(cx, |bootstrap, _| bootstrap.set_waiting_screen_shown(shown));
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.bootstrap.update(cx, |bootstrap, _| bootstrap.cancel());
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.bootstrap.update(cx, LibraryBootstrap::leave);
        if self.is_running() {
            self.step = CodeStep::Entering;
        }
        self.ready.take();
        self.clear_reading(cx);
    }

    pub fn take_ready(&mut self) -> Option<PreparedSetup<H::Prepared>> {
        self.ready.take()
    }

    fn decode(&mut self, cx: &mut Context<Self>) -> bool {
        self.resumed = false;
        let code = code_as_entered(self.code.clone());
        let info = match self.host.decode(code) {
            Ok(info) => info,
            Err(error) => {
                self.show_error(error, cx);
                return false;
            }
        };
        let provider = match &info {
            BridgeCodeInfo::Restore { metadata } | BridgeCodeInfo::Pairing { metadata } => {
                &metadata.provider
            }
            BridgeCodeInfo::Invite { invite } => &invite.metadata.provider,
        };
        if *provider == BridgeCloudProvider::CloudKit
            || !available_cloud_providers().contains(provider)
        {
            self.show_error(
                BridgeError::diagnostic(
                    BridgeErrorCategory::Storage {
                        failure: BridgeStorageFailure::ProviderUnavailable,
                    },
                    "This build cannot use the cloud provider named by the code",
                ),
                cx,
            );
            return false;
        }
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
        if metadata.provider == BridgeCloudProvider::S3 && !metadata.carries_s3_key {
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
        self.start(run, running, cx);
    }

    fn find_unfinished(&mut self, pending: Option<PendingInstallation>, cx: &mut Context<Self>) {
        let host = self.host.clone();
        self.check(
            async move {
                if let Some(join) = host.clone().unfinished_joins().await?.into_iter().next() {
                    return Ok(Some(Unfinished::Join(join)));
                }
                Ok(host.unfinished_restores().await?.into_iter().next().map(Unfinished::Restore))
            },
            move |form, unfinished, cx| match unfinished {
                Some(Unfinished::Join(join)) => form.start_join(join, cx),
                Some(Unfinished::Restore(restore)) => {
                    form.resumed = true;
                    form.start(
                        BootstrapRun::Restore(RestoreLibrary::Resume(restore)),
                        RunningCode::Restore,
                        cx,
                    );
                }
                None => form.step = pending.map_or(CodeStep::Entering, PendingInstallation::step),
            },
            cx,
        );
    }

    fn start_join(&mut self, join: H::Join, cx: &mut Context<Self>) {
        self.resumed = true;
        let invite = H::join_info(&join);
        self.resumed_join = Some(invite.clone());
        self.start(BootstrapRun::Join(JoinLibrary::Resume(join)), RunningCode::Invite(invite), cx);
    }

    fn start(&mut self, run: BootstrapRun<H>, running: RunningCode, cx: &mut Context<Self>) {
        if self.is_running() || self.ready.is_some() {
            return;
        }
        self.error = None;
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
                self.ready = Some(PreparedSetup { library, warning });
                CodeStep::Ready
            }
            Ok(BootstrapOutcome::Declined) => match running {
                RunningCode::Invite(invite) => CodeStep::InviteEnded(invite),
                RunningCode::Pairing => CodeStep::PairingEnded,
                RunningCode::Restore => {
                    self.show_error(
                        BridgeError::internal("A restore returned a declined result"),
                        cx,
                    );
                    return;
                }
            },
            Ok(BootstrapOutcome::JoinRequestSent) => {
                self.continue_pending(PendingInstallation::JoinRequestSent, cx);
                return;
            }
            Ok(BootstrapOutcome::CallUnderWay) => {
                self.continue_pending(PendingInstallation::CallUnderWay, cx);
                return;
            }
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => CodeStep::Entering,
            Err(error) => {
                self.show_error(error, cx);
                return;
            }
        };
        cx.notify();
    }

    fn continue_pending(&mut self, reason: PendingInstallation, cx: &mut Context<Self>) {
        if self.resumed {
            self.step = reason.step();
            cx.notify();
        } else {
            self.find_unfinished(Some(reason), cx);
        }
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
                drop(form.update(cx, |form, cx| {
                    match answer {
                        Ok(value) => apply(form, value, cx),
                        Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {
                            form.step = CodeStep::Entering
                        }
                        Err(error) => form.show_error(error, cx),
                    }
                    cx.notify();
                }));
                drop(command);
            })
        });
        cx.notify();
    }

    fn show_error(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        self.step = match error.unreadable_installation_library_id() {
            Some(id) => CodeStep::Damaged(id.to_owned()),
            None => CodeStep::Entering,
        };
        self.error = Some(error);
        cx.notify();
    }
}
