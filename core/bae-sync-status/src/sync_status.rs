//! The sync status as the status line and the activity list show it:
//! coven's sync state, what a retry would do
//! and why the last start failed, and the action each pending record offers
//! where another surface shows the record.

use bae_diagnostics::UiError;
use bae_store::ReadContext;
use bae_store::{DbError, Store};

use crate::sync_shown::StoredAt;

mod copy_reset_notice;
pub mod fragments;
mod kept_by;
pub mod relay;
mod setup_calls;
mod start_failure;
mod status_query;
mod storage_setup;
pub use copy_reset_notice::CopyResetNotice;
pub use kept_by::{Barriers, KeepingComputer, KeepingHere, KeptBy};
pub use relay::{ComputerAtRelay, DeviceAtRelay, PhoneVouch, Relay, RelaySwitch, VouchStanding};
pub use setup_calls::{
    s3_location, storage_setup_finishing, storage_setup_share, AccessKeyOutcome, S3ConfigData,
    SetupCallError,
};
pub use start_failure::StartFailureRecordError;
pub use status_query::{subscribe_sync_status, sync_status_on};
#[cfg(any(test, feature = "test-utils"))]
pub use storage_setup::listed_setups_for_test;
pub use storage_setup::{SetupDismissError, StorageSetupState};

/// The library's sync status rows over the store.
#[derive(Clone)]
pub struct SyncStatus {
    /// The store every read and write of the sync status runs through.
    store: Store,
}

impl std::fmt::Debug for SyncStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncStatus").finish_non_exhaustive()
    }
}

impl SyncStatus {
    pub fn new(store: Store) -> Self {
        SyncStatus { store }
    }
}

/// Sync activity and what stops it: coven's sync state beside what the
/// library holds, read in one statement ([`sync_status_on`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SyncStatusSnapshot {
    /// coven's sync state and when sync last finished, as coven computes
    /// them from what it knows (`coven_sync_state`).
    pub coven: coven::SyncStatus,
    /// Why this device's last attempt to start sync failed, while that
    /// stands.
    pub error: Option<bae_diagnostics::UiError>,
    /// What the person's retry would do now, as coven decides it: run a
    /// pass, or be answered at once without one.
    pub retry_effect: coven::RetryEffect,
    /// A storage setup running, or one that ended undone and that the
    /// person hasn't dismissed.
    pub storage_setup: Option<StorageSetupState>,
    /// The location recorded on this device, with its account and folder
    /// labels, while one is.
    pub location: Option<coven::StorageConfig>,
    /// The computer that keeps the library, where a computer does.
    pub kept_by: Option<KeptBy>,
    /// What keeps this device and the library's other devices from each
    /// other, in a library that a computer keeps.
    pub barriers: Barriers,
}

/// The library's cloud home, as this device knows it.
#[derive(Debug, Clone, PartialEq)]
pub enum CloudHome {
    /// No storage location is recorded and no setup runs.
    Absent,
    /// A setup runs and has recorded no location yet: coven records one as
    /// the setup ends.
    SettingUp,
    /// Where this device has recorded the library is stored in the cloud.
    Recorded(coven::StorageConfig),
    /// This computer keeps the library.
    KeptHere,
    /// Another computer keeps the library.
    KeptOn(KeepingComputer),
}

/// Why this device isn't in the library, as the failure's detail says it.
fn removal_text(removal: coven::Removal) -> &'static str {
    match removal {
        coven::Removal::Device => "an admin removed this device from the library",
        coven::Removal::Member => {
            "an admin removed this device's person from the library, or the person left it"
        }
        coven::Removal::NeverAdmitted => "the library refused this device's admission",
    }
}

/// Why this installation can't send, as the failure's detail says it.
fn reset_text(reason: &coven::ResetReason) -> &'static str {
    match reason {
        coven::ResetReason::Replaced => {
            "a reset or restore registered another installation in this one's place"
        }
        coven::ResetReason::DeviceIdInUse => {
            "another installation uses this device's id, and this copy lacks the other \
             installation's newer changes"
        }
        coven::ResetReason::MemberKeysReplaced { .. } => {
            "another of the person's devices replaced their keys, and this device does not \
             hold the new ones"
        }
    }
}

/// The category a whole-pass sync failure shows under.
fn sync_failure_category(error: &coven::SyncFailure) -> bae_diagnostics::UiErrorCategory {
    use bae_diagnostics::UiErrorCategory as C;
    match error {
        coven::SyncFailure::UpdateRequired(_) => C::SyncUpdateRequired,
        coven::SyncFailure::DeviceIdInUse(_) => C::DeviceResetRequired,
        // An admin removed this device or its person from the library, or no
        // admin admitted the device (coven §13.2).
        coven::SyncFailure::Removed(_) => C::DeviceRemoved,
        coven::SyncFailure::MemberKeysReplaced { .. } => C::MemberKeysReplaced,
        coven::SyncFailure::Storage(error) => bae_diagnostics::storage_error_category(error),
        coven::SyncFailure::Operation(record) | coven::SyncFailure::Audience(record) => {
            bae_diagnostics::pending_reason_category(&record.reason)
        }
        coven::SyncFailure::Other(_) => C::Internal,
    }
}

/// The category a whole-pass failure the last pass keeps shows under, as
/// [`sync_failure_category`] classes the failure it was.
fn status_failure_category(failure: &coven::StatusFailure) -> bae_diagnostics::UiErrorCategory {
    use bae_diagnostics::UiErrorCategory as C;
    match failure {
        coven::StatusFailure::UpdateRequired(_) => C::SyncUpdateRequired,
        coven::StatusFailure::DeviceIdInUse(_) => C::DeviceResetRequired,
        coven::StatusFailure::Removed(_) => C::DeviceRemoved,
        coven::StatusFailure::MemberKeysReplaced { .. } => C::MemberKeysReplaced,
        coven::StatusFailure::Storage(failure) => bae_diagnostics::storage_category(*failure),
        coven::StatusFailure::Operation(record) | coven::StatusFailure::Audience(record) => {
            bae_diagnostics::pending_reason_category(&record.reason)
        }
        coven::StatusFailure::Other => C::Internal,
    }
}

/// What the person's retry came to: the first sync pass after the request,
/// as coven's `retry_now` answers it.
#[derive(Debug, Clone)]
pub enum SyncRetryOutcome {
    /// The pass reached its read end.
    Synced,
    /// The pass failed, or a failure only the person can clear (new
    /// credentials, an update, a reset) holds every pass.
    Failed(UiError),
    /// The storage provider asked every request to wait until then; the pass
    /// runs once it ends.
    CoolingDown { until: std::time::SystemTime },
    /// Sync isn't running, so no pass followed the request.
    NotSyncing,
}

impl From<coven::RetryOutcome> for SyncRetryOutcome {
    fn from(outcome: coven::RetryOutcome) -> Self {
        match outcome {
            coven::RetryOutcome::Synced { .. } => Self::Synced,
            coven::RetryOutcome::Failed(failure) => Self::Failed(pass_failure(&failure)),
            coven::RetryOutcome::CoolingDown { until } => Self::CoolingDown { until },
            coven::RetryOutcome::NotSyncing => Self::NotSyncing,
        }
    }
}

/// The category of a pass that got no answer: the computer that keeps the
/// library did not answer, or nothing on the way to storage did.
fn offline_category(failure: coven::StorageFailure) -> bae_diagnostics::UiErrorCategory {
    use bae_diagnostics::UiErrorCategory as C;
    match failure {
        coven::StorageFailure::ComputerNotReached => C::Storage(failure),
        _ => C::Network,
    }
}

/// What a failed pass shows the person, under the category the status
/// line would show it. A slot blocked since before this process opened has no
/// error of its own, so its reason is the detail.
fn pass_failure(failure: &coven::PassFailure) -> UiError {
    match failure {
        coven::PassFailure::Offline { error } => {
            UiError::of(offline_category(error.failure()), error.as_ref())
        }
        coven::PassFailure::Failed { error } => UiError::of(sync_failure_category(error), error),
        coven::PassFailure::Blocked { slot, reason, error } => {
            waiting_failure(&coven::PendingSubject::Slot(*slot), reason, error.as_deref())
        }
    }
}

/// What a condition coven holds work on shows the person: a blocked slot's,
/// or a pending record's that names the sync state. It shows the error coven
/// keeps for it, or with none, as for a device that opened already blocked or
/// after the library reopens, the subject that waits and its reason.
fn waiting_failure(
    subject: &coven::PendingSubject,
    reason: &coven::PendingReason,
    error: Option<&str>,
) -> UiError {
    let category = bae_diagnostics::pending_reason_category(reason);
    match error {
        Some(error) => UiError::diagnostic(category, error),
        None => UiError::diagnostic(category, format!("{subject:?} waits: {reason:?}")),
    }
}

impl SyncStatusSnapshot {
    /// The status of a library that isn't open, from coven's read of its
    /// closed store: sync doesn't run, and what an open library reads from
    /// its tables, a failed start and a storage setup, is not read. `kept_here`
    /// says whether this computer keeps it.
    pub fn closed(
        coven: coven::SyncStatus,
        location: Option<coven::StorageConfig>,
        kept_here: bool,
    ) -> Result<Self, DbError> {
        // A closed library has no connection to another computer.
        let route = (!kept_here).then_some(coven::ComputerRoute::None);
        let kept_by = KeptBy::at(location.as_ref(), route)?;
        Ok(Self {
            coven,
            error: None,
            retry_effect: coven::RetryEffect::NotSyncing,
            storage_setup: None,
            location,
            kept_by,
            barriers: Barriers::default(),
        })
    }

    /// The provider of the location recorded on this device, while one is.
    pub fn provider(&self) -> Option<coven::CloudProvider> {
        self.location.as_ref().map(coven::StorageConfig::provider)
    }

    /// The folder label the latest connection read, when the recorded provider has one.
    pub(crate) fn folder_to_open(&self) -> Option<&coven::FolderLabel> {
        match self.location.as_ref()? {
            coven::StorageConfig::Dropbox { folder_label, .. }
            | coven::StorageConfig::OneDrive { folder_label, .. } => folder_label.as_ref(),
            coven::StorageConfig::S3 { .. }
            | coven::StorageConfig::CloudKit { .. }
            | coven::StorageConfig::OwnComputer { .. } => None,
        }
    }

    /// Where the library is stored, as the words of a cause name it; none
    /// while no location is recorded.
    pub(crate) fn stored_at(&self) -> Option<StoredAt> {
        match &self.kept_by {
            Some(KeptBy::ThisComputer) => Some(StoredAt::ThisComputer),
            Some(KeptBy::Another(computer)) => Some(StoredAt::Computer(computer.name.clone())),
            None => self.provider().map(StoredAt::Cloud),
        }
    }

    /// Storage is set up on this device: a location is recorded and this
    /// device holds its credentials, as coven's sync state says.
    pub(crate) fn storage_set_up(&self) -> bool {
        !matches!(
            self.coven.state,
            coven::SyncState::NotSynced | coven::SyncState::SignedOut { cause: None, .. }
        )
    }

    /// The library's cloud home. A setup that runs over a recorded location
    /// leaves it recorded.
    pub fn cloud_home(&self) -> CloudHome {
        match (&self.kept_by, &self.location, &self.storage_setup) {
            (Some(KeptBy::ThisComputer), _, _) => CloudHome::KeptHere,
            (Some(KeptBy::Another(computer)), _, _) => CloudHome::KeptOn(computer.clone()),
            (None, Some(location), _) => CloudHome::Recorded(location.clone()),
            (None, None, Some(StorageSetupState::Running)) => CloudHome::SettingUp,
            (None, None, Some(StorageSetupState::Undone { .. }) | None) => CloudHome::Absent,
        }
    }

    /// The name of the computer that keeps the library, while it does not
    /// answer.
    pub fn computer_away(&self) -> Option<&str> {
        match (&self.kept_by, &self.coven.state) {
            (Some(KeptBy::Another(computer)), coven::SyncState::ComputerNotReached { .. }) => {
                Some(&computer.name)
            }
            _ => None,
        }
    }

    /// A pass is moving, or a file is being sent or downloaded, as coven's
    /// sync state says.
    pub fn syncing(&self) -> bool {
        matches!(self.coven.state, coven::SyncState::Syncing(_))
    }

    /// How the last pass ended, while it is what names coven's sync state:
    /// offline, or a failure the pass met. A synced or moving state, or one
    /// a pending record names, has no pass behind it.
    pub fn shown_pass(&self) -> Option<&coven::LastPass> {
        match self.shown_cause()? {
            coven::SyncCause::Pass(pass) => Some(pass),
            coven::SyncCause::Pending(_) => None,
        }
    }

    /// What names coven's sync state, while a failure names it: how the last
    /// pass ended, or a pending record. A synced or moving state has none.
    fn shown_cause(&self) -> Option<&coven::SyncCause> {
        use coven::SyncState as S;
        let cause = match &self.coven.state {
            S::Offline(cause)
            | S::OfflineWithUnsentChanges(cause)
            | S::ComputerNotReached { cause, .. }
            | S::SignedOut { cause: Some(cause), .. }
            | S::NoAccess(cause)
            | S::StorageFull(cause)
            | S::FolderMissing(cause)
            | S::ClockWrong(cause)
            | S::UpdateNeeded(cause)
            | S::Failed(cause) => cause,
            S::NotSynced
            | S::Removed { .. }
            | S::NeedsReset { .. }
            | S::Syncing(_)
            | S::WaitingToSync(_)
            | S::Synced
            | S::SignedOut { cause: None, .. } => return None,
        };
        Some(cause)
    }

    /// The failure the Activity panel lists as sync's: why this device's last
    /// start failed, a removed device or one that needs a reset, or what
    /// names a failed state, the last pass or a pending record. A computer
    /// that keeps the library and does not answer is no failure: it sleeps.
    pub fn failure(&self) -> Option<UiError> {
        if let Some(error) = &self.error {
            return Some(error.clone());
        }
        use bae_diagnostics::UiErrorCategory as C;
        match &self.coven.state {
            coven::SyncState::Removed { removal, .. } => {
                return Some(UiError::diagnostic(C::DeviceRemoved, removal_text(*removal)))
            }
            coven::SyncState::NeedsReset { reason, .. } => {
                return Some(UiError::diagnostic(C::DeviceResetRequired, reset_text(reason)))
            }
            coven::SyncState::ComputerNotReached { .. } => return None,
            _ => {}
        }
        let failure = self.cause_failure()?;
        match (&self.coven.state, failure) {
            // Storage signed the device out: the provider is the problem the
            // person reads, and the cause's error stays the detail.
            (
                coven::SyncState::SignedOut { provider, .. },
                UiError::Diagnostic { detail, fields, .. },
            ) => Some(UiError::Diagnostic { category: C::SignedOut(*provider), detail, fields }),
            (_, failure) => Some(failure),
        }
    }

    /// What names a failed state: the last pass or a pending record.
    fn cause_failure(&self) -> Option<UiError> {
        let pass = match self.shown_cause()? {
            coven::SyncCause::Pass(pass) => pass,
            coven::SyncCause::Pending(record) => {
                return Some(waiting_failure(
                    &record.subject,
                    &record.reason,
                    record.cause.as_deref(),
                ))
            }
        };
        match pass {
            coven::LastPass::Offline { failure, error } => {
                Some(UiError::diagnostic(offline_category(*failure), error))
            }
            coven::LastPass::Failed { failure, error } => {
                Some(UiError::diagnostic(status_failure_category(failure), error))
            }
            coven::LastPass::Blocked { slot, reason, error } => {
                Some(waiting_failure(&coven::PendingSubject::Slot(*slot), reason, error.as_deref()))
            }
            coven::LastPass::Synced => None,
        }
    }

    /// The failure to log as this status follows `last`: one coven doesn't
    /// log itself, as it appears or changes. The same failure read again, or
    /// a change to anything else, logs nothing more.
    pub fn failure_to_log(&self, last: Option<&Self>) -> Option<UiError> {
        let failure = self.failure_coven_does_not_log();
        if last.and_then(Self::failure_coven_does_not_log) == failure {
            return None;
        }
        failure
    }

    /// The failure, unless coven logs it itself: coven logs the error that
    /// blocked a slot, each failed attempt of its own operations, each failed
    /// load or rebuild of a part of the library and each pending record's
    /// error, once per change, so logging them here would repeat its line.
    fn failure_coven_does_not_log(&self) -> Option<UiError> {
        let logged_by_coven = self.error.is_none()
            && matches!(
                self.shown_cause(),
                Some(
                    coven::SyncCause::Pending(_)
                        | coven::SyncCause::Pass(
                            coven::LastPass::Blocked { .. }
                                | coven::LastPass::Failed {
                                    failure: coven::StatusFailure::Operation(_)
                                        | coven::StatusFailure::Audience(_),
                                    ..
                                }
                        )
                )
            );
        if logged_by_coven {
            return None;
        }
        self.failure()
    }
}

#[cfg(test)]
#[path = "sync_status_tests.rs"]
pub(crate) mod tests;

/// A copy of the library behind another installation that uses this device's
/// id: it lacks the other installation's newer changes, and core resets it at
/// once, without asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyBehind {
    /// Where the reset loads the library from.
    pub from: StoredAt,
    /// The edits and files this copy never sent, which the reset discards.
    pub unsent: coven::UnsentWork,
}

/// Why the wait for a copy behind another installation failed.
#[derive(Debug, thiserror::Error)]
pub enum CopyBehindError {
    /// The sync state's read failed, or the library closed.
    #[error(transparent)]
    Read(#[from] bae_store::live_query::LiveQueryError),
    /// Sync found this copy behind, and the library records no storage that a
    /// reset could load it from.
    #[error("this copy is behind another installation, and the library records no storage")]
    NoStorage,
}

impl CopyBehind {
    /// The copy that `status` says is behind; none for any other state. Fails
    /// when the library records no storage to reset the copy from.
    pub fn of(status: &SyncStatusSnapshot) -> Result<Option<Self>, CopyBehindError> {
        match status.coven.state {
            coven::SyncState::NeedsReset { reason: coven::ResetReason::DeviceIdInUse, unsent } => {
                let from = status.stored_at().ok_or(CopyBehindError::NoStorage)?;
                Ok(Some(Self { from, unsent }))
            }
            _ => Ok(None),
        }
    }
}
