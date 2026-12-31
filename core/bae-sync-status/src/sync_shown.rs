//! What the Sync page's top block shows for a sync state: the state in words,
//! the color it reads in, its cause and its fix, and when sync last
//! finished. coven gives the state, and ranks it when several hold; this
//! picks the words and the fix.

use crate::sync_status::{StorageSetupState, SyncStatusSnapshot};
use bae_diagnostics::UiError;
use coven::{
    CloudProvider, LocalFailure, PendingReason, Removal, ResetReason, RetryEffect, SyncCause,
    SyncState, SyncWait,
};
use std::time::SystemTime;

/// The color a state reads in: gray for what is ordinary, green for synced,
/// amber for what needs a look soon, red for what stops sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncTone {
    Neutral,
    Success,
    Warning,
    Danger,
}

/// The state, named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatusWord {
    /// No storage is set up on this device.
    NotSynced,
    /// A storage setup runs, its call's or one that sync's connection
    /// finishes.
    SettingUpStorage,
    Syncing,
    WaitingToSync,
    Synced,
    OfflineWithUnsentChanges,
    Offline,
    UpdateNeeded,
    /// Signed out of the provider; an S3 library has no sign-in, so its key
    /// was not accepted.
    SignedOut(CloudProvider),
    DeviceNeedsReset,
    /// Another of the person's devices made a new restore code, which
    /// replaced the keys this device holds: sync stays stopped until the
    /// person scans the new code.
    NewRestoreCode,
    NoAccess,
    FolderMissing,
    ClockWrong,
    RemovedFromTheLibrary,
    StorageFull,
    SyncFailed,
}

/// Why a state is what it is, in words.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncCauseLine {
    /// The library's folder, bucket or zone is gone from the provider.
    FolderMissing(CloudProvider),
    /// This device needs a copy of the library that another device has yet to
    /// save, and nothing comes in or goes out until one does.
    AwaitingFreshCopy,
    /// The provider gave no response.
    Offline {
        /// Changes or files wait on this device to go out.
        unsent_changes: bool,
    },
    /// The last try failed in a way that clears by itself, and sync tries
    /// again at `at`.
    Retrying {
        provider: CloudProvider,
        at: SystemTime,
    },
    /// The provider asked every request to wait until `until`.
    ProviderWait {
        provider: CloudProvider,
        until: SystemTime,
    },
    UpdateBae,
    /// The account is signed in to the provider and may not use the library.
    NoAccess(CloudProvider),
    /// The provider refuses requests because this device's clock is off.
    ClockWrong,
    /// This device is no longer in the library.
    Removed(Removal),
    /// The provider has no space left.
    StorageFull(CloudProvider),
    /// This device is signed out of the provider, so the changes it made
    /// stay on it until the person signs in again from bae. An S3 library
    /// has no sign-in: its storage refuses the access key.
    SignedOut(CloudProvider),
    /// iCloud refuses the account, so the changes this device made stay on it
    /// until the person signs in to iCloud in the system's settings.
    ICloudAccountRefused,
    /// A file this device uploads is missing or changed since import; it
    /// stays in the way until it is back as it was.
    FileMissingOrChanged,
    /// Another copy of bae replaced this device in the library, or uses its
    /// device id.
    DeviceReplaced,
    /// The disk on this device is full.
    DeviceDiskFull,
    /// The operating system refused bae a file it needs.
    DeviceDiskDenied,
    DeviceKeysUnreadable,
    /// bae's own failure on this device. Sync retries a failure of the
    /// library's database, of the device's disk other than a full disk or a
    /// refused file, of decryption, of an operation of coven's own or of bae,
    /// or of coven's copy of an image bae made failing its check. It does not
    /// retry a migration of bae's that can't run over the rows that devices
    /// wrote: bae tries that again when it starts.
    BaeProblemOnDevice,
    /// Another of the person's devices made a new restore code: entering it
    /// restores the library on this device as a new device, and the restore
    /// discards what this device has not sent, since coven refuses every
    /// write signed with the keys the new code replaced.
    EnterNewRestoreCode {
        /// The name of the person's own device that made the code; none when
        /// this device has not read who made it, or an admin made it.
        device: Option<String>,
    },
    /// The provider refused a request, told as the provider told it.
    ProviderError {
        provider: CloudProvider,
        /// The provider's words; none when coven's record kept none.
        detail: Option<String>,
    },
    DataDamaged,
    /// Any other pending condition, in the words of its pending record.
    Pending(PendingReason),
    /// A failure told as its category line: why the last start failed, or
    /// how the last pass failed.
    Failure(UiError),
}

/// Why this device needs a reset from the cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncResetCause {
    /// Another installation replaced this one, or uses its device id.
    Replaced,
    /// coven refuses data as damaged.
    DataDamaged,
}

/// What the person can do about the state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncFix {
    RetryNow,
    /// Start sync again: after a start that failed, or to try again a
    /// failure sync holds until the person has fixed its cause.
    Reconnect,
    CheckForUpdates,
    /// Sign in from bae and reconnect the location: Dropbox, OneDrive, and
    /// iCloud on a device that holds no sign-in for it.
    SignIn(CloudProvider),
    EnterAccessKey,
    /// iCloud signs in and manages its space in the system's settings.
    OpenSystemSettings,
    ResetDevice(SyncResetCause),
    /// Open the restore screen for the person's new restore code, after
    /// another of their devices made it.
    EnterRestoreCode,
    RemoveFromThisDevice,
    OpenInBrowser(coven::FolderLabel),
}

/// The top block of the Sync page.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncShown {
    pub status: SyncStatusWord,
    pub tone: SyncTone,
    pub cause: Option<SyncCauseLine>,
    pub fix: Option<SyncFix>,
    /// When sync last finished, under a state that is a problem (amber or
    /// red) and never under one that isn't.
    pub last_synced: Option<SystemTime>,
}

impl SyncShown {
    fn new(status: SyncStatusWord, tone: SyncTone) -> Self {
        Self { status, tone, cause: None, fix: None, last_synced: None }
    }

    /// The state with `cause`; none when the sentence names a provider and
    /// no location is recorded.
    fn because(mut self, cause: impl Into<Option<SyncCauseLine>>) -> Self {
        self.cause = cause.into();
        self
    }

    fn fixed_by(mut self, fix: SyncFix) -> Self {
        self.fix = Some(fix);
        self
    }
}

impl SyncStatusSnapshot {
    /// The state to show: coven's, in words, with its cause and fix. While a
    /// storage setup runs it names the setup in place of any state that is
    /// no problem. A start that failed with storage set up is a failure with
    /// that start's error as its cause and Reconnect as its fix.
    pub fn shown(&self) -> SyncShown {
        let mut shown = self.shown_state();
        if shown.tone == SyncTone::Warning || shown.tone == SyncTone::Danger {
            shown.last_synced = self.coven.last_synced;
        }
        shown
    }

    fn shown_state(&self) -> SyncShown {
        use SyncStatusWord as W;
        use SyncTone as T;
        let setting_up = self.storage_setup == Some(StorageSetupState::Running);
        let state = &self.coven.state;
        if setting_up
            && matches!(
                state,
                SyncState::NotSynced
                    | SyncState::SignedOut { cause: None, .. }
                    | SyncState::Syncing(_)
                    | SyncState::Synced
                    | SyncState::WaitingToSync(_)
            )
        {
            return SyncShown::new(W::SettingUpStorage, T::Neutral);
        }
        if let Some(error) = &self.error {
            if self.storage_set_up() {
                return self.start_failed(error.clone());
            }
        }
        match state {
            SyncState::NotSynced => SyncShown::new(W::NotSynced, T::Neutral),
            SyncState::Syncing(_) => SyncShown::new(W::Syncing, T::Neutral),
            SyncState::Synced => SyncShown::new(W::Synced, T::Success),
            SyncState::WaitingToSync(wait) => self.waiting(wait),
            SyncState::Offline(_) => SyncShown::new(W::Offline, T::Warning)
                .because(SyncCauseLine::Offline { unsent_changes: false }),
            SyncState::OfflineWithUnsentChanges(_) => {
                SyncShown::new(W::OfflineWithUnsentChanges, T::Warning)
                    .because(SyncCauseLine::Offline { unsent_changes: true })
            }
            SyncState::SignedOut { provider, cause } => self.signed_out(*provider, cause.as_ref()),
            SyncState::NoAccess(_) => SyncShown::new(W::NoAccess, T::Danger)
                .because(self.provider().map(SyncCauseLine::NoAccess))
                .fixed_by(SyncFix::Reconnect),
            SyncState::StorageFull(_) => SyncShown::new(W::StorageFull, T::Danger)
                .because(self.provider().map(SyncCauseLine::StorageFull))
                .fixed_by(self.full_storage_fix()),
            SyncState::FolderMissing(_) => SyncShown::new(W::FolderMissing, T::Danger)
                .because(self.provider().map(SyncCauseLine::FolderMissing))
                .fixed_by(SyncFix::Reconnect),
            SyncState::ClockWrong(_) => SyncShown::new(W::ClockWrong, T::Danger)
                .because(SyncCauseLine::ClockWrong)
                .fixed_by(SyncFix::Reconnect),
            SyncState::UpdateNeeded(_) => SyncShown::new(W::UpdateNeeded, T::Warning)
                .because(SyncCauseLine::UpdateBae)
                .fixed_by(SyncFix::CheckForUpdates),
            SyncState::Removed { removal, .. } => {
                SyncShown::new(W::RemovedFromTheLibrary, T::Danger)
                    .because(SyncCauseLine::Removed(*removal))
                    .fixed_by(SyncFix::RemoveFromThisDevice)
            }
            SyncState::NeedsReset {
                reason: ResetReason::MemberKeysReplaced { member, by },
                ..
            } => {
                let device = by
                    .as_ref()
                    .filter(|replacer| replacer.member == *member)
                    .map(|replacer| replacer.device.name.clone());
                SyncShown::new(W::NewRestoreCode, T::Warning)
                    .because(SyncCauseLine::EnterNewRestoreCode { device })
                    .fixed_by(SyncFix::EnterRestoreCode)
            }
            SyncState::NeedsReset {
                reason: ResetReason::Replaced | ResetReason::DeviceIdInUse,
                ..
            } => SyncShown::new(W::DeviceNeedsReset, T::Danger)
                .because(SyncCauseLine::DeviceReplaced)
                .fixed_by(SyncFix::ResetDevice(SyncResetCause::Replaced)),
            // A retry reads the same damaged bytes, so only a reset gets
            // past them.
            SyncState::Failed(cause) => match self.failure_cause(cause) {
                damaged @ SyncCauseLine::DataDamaged => {
                    SyncShown::new(W::DeviceNeedsReset, T::Danger)
                        .because(damaged)
                        .fixed_by(SyncFix::ResetDevice(SyncResetCause::DataDamaged))
                }
                line => SyncShown::new(W::SyncFailed, T::Danger)
                    .because(line)
                    .fixed_by(self.failure_fix(cause)),
            },
        }
    }

    /// The fix of full storage: the folder's page in the browser or the
    /// system's iCloud settings, and where bae can open neither, a retry.
    fn full_storage_fix(&self) -> SyncFix {
        match (self.folder_to_open(), self.provider()) {
            (Some(folder), _) => SyncFix::OpenInBrowser(folder.clone()),
            (None, Some(CloudProvider::CloudKit)) => SyncFix::OpenSystemSettings,
            (None, _) => self.retry_fix(),
        }
    }

    /// The fix of a failure no state names. coven keeps a rebuild whose
    /// migration failed through every retry, and a bae with a migration that
    /// runs clears it.
    fn failure_fix(&self, cause: &SyncCause) -> SyncFix {
        match cause {
            SyncCause::Pending(record) if record.reason == PendingReason::RebuildFailed => {
                SyncFix::CheckForUpdates
            }
            SyncCause::Pending(_) | SyncCause::Pass(_) => self.retry_fix(),
        }
    }

    /// The fix that tries sync again. A retry runs no pass while sync holds a
    /// failure until the person has fixed its cause, and starting sync tries
    /// it again.
    fn retry_fix(&self) -> SyncFix {
        if self.retry_effect == RetryEffect::Failed {
            SyncFix::Reconnect
        } else {
            SyncFix::RetryNow
        }
    }

    /// A start that failed with storage set up on this device. Only another
    /// start drops the recorded failure, whether or not a loop runs beside
    /// it, so the fix is Reconnect.
    fn start_failed(&self, error: UiError) -> SyncShown {
        SyncShown::new(SyncStatusWord::SyncFailed, SyncTone::Danger)
            .because(SyncCauseLine::Failure(error))
            .fixed_by(SyncFix::Reconnect)
    }

    fn waiting(&self, wait: &SyncWait) -> SyncShown {
        use SyncStatusWord::WaitingToSync;
        let amber = SyncShown::new(WaitingToSync, SyncTone::Warning);
        match wait {
            SyncWait::Retrying { at } => amber
                .because(
                    self.provider().map(|provider| SyncCauseLine::Retrying { provider, at: *at }),
                )
                .fixed_by(SyncFix::RetryNow),
            SyncWait::CoolingDown { until } => amber.because(
                self.provider()
                    .map(|provider| SyncCauseLine::ProviderWait { provider, until: *until }),
            ),
            SyncWait::Snapshot { .. } => amber.because(SyncCauseLine::AwaitingFreshCopy),
            SyncWait::KeyCopy { .. } => amber,
            // Sync is not running, so it waits for nothing.
            SyncWait::NotSyncing => SyncShown::new(WaitingToSync, SyncTone::Neutral),
        }
    }

    fn signed_out(&self, provider: CloudProvider, cause: Option<&SyncCause>) -> SyncShown {
        use SyncStatusWord::SignedOut;
        let (line, fix) = match provider {
            CloudProvider::S3 => (SyncCauseLine::SignedOut(provider), SyncFix::EnterAccessKey),
            // A cause says iCloud refused the account, which signs in from
            // the system's settings. With none, this device holds no sign-in
            // for the location, and bae sets it up again.
            CloudProvider::CloudKit if cause.is_some() => {
                (SyncCauseLine::ICloudAccountRefused, SyncFix::OpenSystemSettings)
            }
            CloudProvider::CloudKit | CloudProvider::Dropbox | CloudProvider::OneDrive => {
                (SyncCauseLine::SignedOut(provider), SyncFix::SignIn(provider))
            }
        };
        SyncShown::new(SignedOut(provider), SyncTone::Warning).because(line).fixed_by(fix)
    }

    /// The words for a failure no state of its own names: what the last pass
    /// or the first pending record that names it says.
    fn failure_cause(&self, cause: &SyncCause) -> SyncCauseLine {
        use coven::{LastPass, StatusFailure};
        let reason = match cause {
            SyncCause::Pending(record) => {
                return self.reason_cause(&record.reason, record.cause.as_deref())
            }
            SyncCause::Pass(LastPass::Blocked { reason, error, .. }) => {
                return self.reason_cause(reason, error.as_deref())
            }
            SyncCause::Pass(LastPass::Failed { failure, error }) => match failure {
                StatusFailure::Operation(record) | StatusFailure::Audience(record) => {
                    return self.reason_cause(&record.reason, Some(error))
                }
                StatusFailure::Storage(failure) => {
                    return self.storage_cause(*failure, error);
                }
                StatusFailure::UpdateRequired(_)
                | StatusFailure::Removed(_)
                | StatusFailure::DeviceIdInUse(_)
                | StatusFailure::Other => None,
            },
            SyncCause::Pass(LastPass::Offline { .. } | LastPass::Synced) => None,
        };
        match (reason, self.failure()) {
            (None, Some(error)) => SyncCauseLine::Failure(error),
            (None, None) => SyncCauseLine::BaeProblemOnDevice,
            (Some(never), _) => never,
        }
    }

    /// A provider failure no state names, as the provider told it.
    fn storage_cause(&self, failure: coven::StorageFailure, error: &str) -> SyncCauseLine {
        match self.provider() {
            Some(provider) => {
                SyncCauseLine::ProviderError { provider, detail: Some(error.to_string()) }
            }
            None => SyncCauseLine::Failure(UiError::diagnostic(
                bae_diagnostics::UiErrorCategory::Storage(failure),
                error,
            )),
        }
    }

    /// The words for a pending condition that names a failure.
    fn reason_cause(&self, reason: &PendingReason, detail: Option<&str>) -> SyncCauseLine {
        use coven::FileMissingReason as M;
        match reason {
            PendingReason::Original { .. } => SyncCauseLine::FileMissingOrChanged,
            // coven's own copy of a file bae made failed its check; the person
            // has no file to put back, and coven retries it by itself.
            PendingReason::FileUnavailable(M::Source(_)) => SyncCauseLine::BaeProblemOnDevice,
            PendingReason::Refused(_) => SyncCauseLine::DataDamaged,
            PendingReason::Failed(LocalFailure::DiskFull) => SyncCauseLine::DeviceDiskFull,
            PendingReason::Failed(LocalFailure::DiskDenied) => SyncCauseLine::DeviceDiskDenied,
            PendingReason::Failed(LocalFailure::DiskOther) => SyncCauseLine::BaeProblemOnDevice,
            PendingReason::Failed(LocalFailure::KeyCustody) => SyncCauseLine::DeviceKeysUnreadable,
            PendingReason::Failed(LocalFailure::Database) => SyncCauseLine::BaeProblemOnDevice,
            PendingReason::Failed(
                LocalFailure::Crypto
                | LocalFailure::Operation
                | LocalFailure::Bug
                | LocalFailure::Shutdown,
            ) => SyncCauseLine::BaeProblemOnDevice,
            // bae's own migration can't run over the rows that devices wrote.
            PendingReason::RebuildFailed => SyncCauseLine::BaeProblemOnDevice,
            PendingReason::Storage { provider, failure: _, answered: _ } => {
                SyncCauseLine::ProviderError {
                    provider: *provider,
                    detail: detail.map(str::to_string),
                }
            }
            PendingReason::Cleanup { cleanup, .. } => self.reason_cause(cleanup, detail),
            other => SyncCauseLine::Pending(other.clone()),
        }
    }
}

#[cfg(test)]
#[path = "sync_shown_tests.rs"]
mod tests;
