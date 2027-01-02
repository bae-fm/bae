use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeBootstrapStep, BridgeCancellation,
    BridgeCloudProvider, BridgeCodeInfo, BridgeCodeMetadata, BridgeCodeS3Key, BridgeError,
    BridgeErrorCategory, BridgeFastValue, BridgeInviteInfo, BridgeS3Credentials,
};
use bae_gpui_bae_kit_services::{
    BootstrapOutcome, JoinControl, JoinLibrary, LibraryBootstrapHost, ResetLibrary, RestoreLibrary,
    UnfinishedSetup,
};

use crate::{
    FakeBridgeHost, FakeLibrarySetup, FakeOpening, FakePreparedLibrary, OwedAnswers, RecordedCall,
};

type Outcome = Result<BootstrapOutcome<FakePreparedLibrary>, BridgeError>;

/// How a call's record names the S3 key it got: by its access key ID, without the secret.
fn access_key_id(credentials: Option<&BridgeS3Credentials>) -> &str {
    credentials.map_or("none", |key| &key.access_key_id)
}

#[derive(Default)]
pub struct FakeBootstrap {
    setup: Mutex<Weak<FakeLibrarySetup>>,
    codes: Mutex<BTreeMap<String, Result<BridgeCodeInfo, BridgeError>>>,
    submitted: Mutex<Vec<String>>,
    answers: Mutex<VecDeque<Outcome>>,
    #[cfg(all(feature = "dev-reset", unix))]
    dev_resets: Mutex<VecDeque<Result<String, BridgeError>>>,
    /// The setup core answers is unfinished: a join as its invite reads, or a restore of a
    /// library.
    unfinished: Mutex<Option<UnfinishedSetup<BridgeInviteInfo, String>>>,
    /// The library of an unfinished join that can't be read.
    damaged: Mutex<Option<String>>,
    /// What each setup's call says first about where it stands.
    first_state: Mutex<Option<BridgeBootstrapState>>,
    /// What cancels the finishing of a reset or a restore that ran last.
    finishing_cancel: Mutex<Option<Arc<BridgeCancellation>>>,
}

impl FakeBootstrap {
    pub(super) fn follow_setup(&self, setup: &Arc<FakeLibrarySetup>) {
        *self.setup.lock().unwrap() = Arc::downgrade(setup);
        setup.say_first(self.first_state.lock().unwrap().clone());
    }

    /// Follows `setup`, whose open has a reset or a restore to finish and is followed already.
    pub(super) fn follow_finishing(&self, setup: &Arc<FakeLibrarySetup>) {
        *self.setup.lock().unwrap() = Arc::downgrade(setup);
        if let Some(state) = self.first_state.lock().unwrap().clone() {
            setup.deliver_state(state);
        }
    }

    pub(super) fn follow_cancel(&self, cancel: Arc<BridgeCancellation>) {
        *self.finishing_cancel.lock().unwrap() = Some(cancel);
    }

    /// Whether the app cancelled the finishing of a reset or a restore that ran last.
    pub fn finishing_was_cancelled(&self) -> bool {
        let cancel = self.finishing_cancel.lock().unwrap();
        let cancel = cancel.as_ref().expect("the fake finished a reset or a restore");
        let cancelled = *cancel.signal().borrow();
        cancelled
    }

    /// Each setup made from now on says `state` as soon as it is followed, as
    /// core's calls say where they stand once they run.
    pub fn first_state(&self, state: BridgeBootstrapState) {
        *self.first_state.lock().unwrap() = Some(state);
    }

    pub fn code(&self, text: String, decoded: Result<BridgeCodeInfo, BridgeError>) {
        self.codes.lock().unwrap().insert(text, decoded);
    }

    pub fn submitted_codes(&self) -> Vec<String> {
        self.submitted.lock().unwrap().clone()
    }

    pub fn answer(&self, outcome: Outcome) {
        self.answers.lock().unwrap().push_back(outcome);
    }

    /// What the next dev reset answers: the library it made, or why it stopped.
    #[cfg(all(feature = "dev-reset", unix))]
    pub fn answer_dev_reset(&self, outcome: Result<String, BridgeError>) {
        self.dev_resets.lock().unwrap().push_back(outcome);
    }

    /// Core answers that the join of `invite` is the unfinished setup.
    pub fn unfinished_join(&self, invite: BridgeInviteInfo) {
        *self.unfinished.lock().unwrap() = Some(UnfinishedSetup::Join(invite));
    }

    /// Core answers that nothing is unfinished.
    pub fn nothing_unfinished(&self) {
        *self.unfinished.lock().unwrap() = None;
    }

    /// Looking for the unfinished setup fails on this library's join until it is discarded.
    pub fn damaged_join(&self, library_id: String) {
        *self.damaged.lock().unwrap() = Some(library_id);
    }

    /// Core answers that a restore of `library_id` is the unfinished setup.
    pub fn unfinished_restore(&self, library_id: String) {
        *self.unfinished.lock().unwrap() = Some(UnfinishedSetup::Restore(library_id));
    }

    pub fn state(&self, state: BridgeBootstrapState) {
        self.setup.lock().unwrap().upgrade().expect("The fixture has a setup").deliver_state(state);
    }

    pub fn step(&self, step: BridgeBootstrapStep) {
        self.setup
            .lock()
            .unwrap()
            .upgrade()
            .expect("The fixture has a setup")
            .deliver_step(BridgeFastValue::BootstrapStep { step });
    }

    pub(super) async fn run(&self, line: &OwedAnswers, op: &str, arguments: &str) -> Outcome {
        line.call(op, arguments, || {
            let staged = self.answers.lock().unwrap().pop_front();
            staged.unwrap_or_else(|| line.unexpected(RecordedCall::new(op, arguments)))
        })
        .await
    }
}

pub struct FakeJoinControl(OwedAnswers);

impl JoinControl for FakeJoinControl {
    fn cancel(&self) {
        self.0.record_infallible("cancel_join");
    }

    fn set_screen_shown(&self, shown: bool) {
        self.0.record_infallible_with("set_screen_shown", &shown.to_string());
    }
}

impl FakeBridgeHost {
    /// Record that a reset of `library_id` was prepared, and give back the id.
    fn prepare_device_reset(&self, library_id: String, device_name: &str) -> String {
        self.line.record_infallible_with(
            "prepare_device_reset",
            &format!("{library_id}, {device_name}"),
        );
        library_id
    }
}

impl LibraryBootstrapHost for FakeBridgeHost {
    type Join = BridgeInviteInfo;
    type Restore = String;
    type JoinControl = FakeJoinControl;

    fn decode(&self, code: String) -> Result<BridgeCodeInfo, BridgeError> {
        self.line.record_infallible("decode_code_info");
        let staged = self.bootstrap.codes.lock().unwrap().get(&code).cloned();
        staged.unwrap_or_else(|| self.line.unexpected(RecordedCall::new("decode_code_info", &code)))
    }

    fn join_info(join: &Self::Join) -> BridgeInviteInfo {
        join.clone()
    }

    fn restore_info(restore: &Self::Restore) -> BridgeCodeMetadata {
        BridgeCodeMetadata {
            library_id: restore.clone(),
            member_id: "member-1".into(),
            provider: BridgeCloudProvider::S3,
            location: None,
            oauth_access: None,
            s3_key: BridgeCodeS3Key::Held,
        }
    }

    fn join_control(&self) -> Arc<Self::JoinControl> {
        Arc::new(FakeJoinControl(self.line.clone()))
    }

    async fn unfinished_setup(
        self: Arc<Self>,
        library_id: Option<String>,
    ) -> Result<Option<UnfinishedSetup<Self::Join, Self::Restore>>, BridgeError> {
        let arguments = match &library_id {
            Some(id) => id,
            None => "",
        };
        self.line
            .call("unfinished_setup", arguments, || {
                match self.bootstrap.damaged.lock().unwrap().clone() {
                    Some(library_id) => Err(BridgeError::diagnostic(
                        BridgeErrorCategory::UnfinishedInstallationUnreadable { library_id },
                        "The fixture cannot read the join",
                    )),
                    None => Ok(self.bootstrap.unfinished.lock().unwrap().clone()),
                }
            })
            .await
    }

    async fn unfinished_join_for(
        self: Arc<Self>,
        id: String,
    ) -> Result<Option<Self::Join>, BridgeError> {
        self.line
            .call("unfinished_join_for", &id, || {
                Ok(match &*self.bootstrap.unfinished.lock().unwrap() {
                    Some(UnfinishedSetup::Join(join)) if join.metadata.library_id == id => {
                        Some(join.clone())
                    }
                    Some(_) | None => None,
                })
            })
            .await
    }

    async fn discard_unfinished_installation(
        self: Arc<Self>,
        id: String,
    ) -> Result<(), BridgeError> {
        self.line
            .call("discard_unfinished_installation", &id, || {
                self.bootstrap.damaged.lock().unwrap().take_if(|damaged| *damaged == id);
                self.bootstrap.unfinished.lock().unwrap().take_if(|unfinished| match unfinished {
                    UnfinishedSetup::Join(join) => join.metadata.library_id == id,
                    UnfinishedSetup::Restore(restore) => *restore == id,
                });
                Ok(())
            })
            .await
    }

    async fn join(
        self: Arc<Self>,
        request: JoinLibrary<Self::Join>,
        _setup: Arc<FakeLibrarySetup>,
        _control: Arc<FakeJoinControl>,
    ) -> Outcome {
        let (op, arguments) = match request {
            JoinLibrary::Invite { code, name, device_name } => {
                self.bootstrap.submitted.lock().unwrap().push(code);
                ("join_with_invite", format!("{name}, {device_name}"))
            }
            JoinLibrary::Pairing { code, credentials, device_name } => {
                self.bootstrap.submitted.lock().unwrap().push(code);
                (
                    "join_with_pairing",
                    format!("{device_name}, access_key_id={}", access_key_id(credentials.as_ref())),
                )
            }
            JoinLibrary::Resume(join) => ("resume_join", join.metadata.library_id),
        };
        self.bootstrap.run(&self.line, op, &arguments).await
    }

    async fn restore(
        self: Arc<Self>,
        request: RestoreLibrary<Self::Restore, FakeOpening>,
        _setup: Arc<FakeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Outcome {
        let (cancelled, _guard) = cancellation.watched();
        let (op, arguments) = match request {
            RestoreLibrary::Code { code, credentials, device_name } => {
                self.bootstrap.submitted.lock().unwrap().push(code);
                (
                    "restore_from_code",
                    format!("{device_name}, access_key_id={}", access_key_id(credentials.as_ref())),
                )
            }
            RestoreLibrary::Replace { library_id, credentials, .. } => (
                "restore_replacing_device",
                format!("{library_id}, access_key_id={}", access_key_id(credentials.as_ref())),
            ),
            RestoreLibrary::Resume(id) => ("resume_restore", id),
        };
        let outcome = self.bootstrap.run(&self.line, op, &arguments).await;
        // A cancelled restore ends as cancelled, whatever answer it was owed.
        if *cancelled.borrow() {
            return Err(BridgeError::Cancelled);
        }
        outcome
    }

    async fn reset(
        self: Arc<Self>,
        request: ResetLibrary,
        setup: Arc<FakeLibrarySetup>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Outcome {
        let (cancelled, _guard) = cancellation.watched();
        // A reset that signs in first says so before it answers.
        if matches!(request, ResetLibrary::ConfirmSignedIn { .. }) {
            setup.deliver_state(BridgeBootstrapState {
                status: BridgeBootstrapStatus::SigningIn { provider: BridgeCloudProvider::Dropbox },
                cancellable: true,
                unanswered: false,
            });
        }
        let (op, arguments) = match request {
            ResetLibrary::Confirm { library_id, device_name } => {
                ("confirm_reset", self.prepare_device_reset(library_id, &device_name))
            }
            ResetLibrary::ConfirmSignedIn { library_id, device_name } => {
                ("confirm_reset_signed_in", self.prepare_device_reset(library_id, &device_name))
            }
        };
        let outcome = self.bootstrap.run(&self.line, op, &arguments).await;
        // A cancelled sign-in ends as cancelled, whatever answer it was owed.
        if *cancelled.borrow() {
            return Err(BridgeError::Cancelled);
        }
        outcome
    }

    #[cfg(all(feature = "dev-reset", unix))]
    async fn dev_reset(
        self: Arc<Self>,
        profile: String,
        device_name: String,
        _setup: Arc<FakeLibrarySetup>,
    ) -> Result<String, BridgeError> {
        let arguments = format!("{profile}, {device_name}");
        self.line
            .call("dev_reset", &arguments, || {
                let staged = self.bootstrap.dev_resets.lock().unwrap().pop_front();
                staged.unwrap_or_else(|| {
                    self.line.unexpected(RecordedCall::new("dev_reset", &arguments))
                })
            })
            .await
    }
}
