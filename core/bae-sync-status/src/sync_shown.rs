//! What the Sync page's top block shows for a sync state: the state in words,
//! the color it reads in, its cause and its fix, and when sync last
//! finished. coven gives the state, and ranks it when several hold; this
//! picks the words and the fix.

use crate::sync_status::KeptBy;
use crate::sync_status::{StorageSetupState, SyncStatusSnapshot};
use bae_diagnostics::UiError;
use bae_store::DbError;
use coven::{
    CloudProvider, LocalFailure, PendingReason, Removal, ResetReason, RetryEffect, StorageLimit,
    SyncCause, SyncState, SyncWait,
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

/// Where a library is stored, as the words about it name the place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredAt {
    Cloud(CloudProvider),
    /// On this computer, which keeps the library: the shared copy.
    ThisComputer,
    /// On the computer with this name.
    Computer(String),
}

impl StoredAt {
    /// Where a library at `location` is stored. `kept_here` says whether this
    /// computer keeps it, which the location alone does not say.
    pub fn of(location: &coven::StorageConfig, kept_here: bool) -> Result<Self, DbError> {
        Ok(match location {
            coven::StorageConfig::OwnComputer { .. } if kept_here => Self::ThisComputer,
            coven::StorageConfig::OwnComputer { .. } => {
                Self::Computer(bae_store::network::keeping_computer_name(location)?.to_owned())
            }
            coven::StorageConfig::S3 { .. }
            | coven::StorageConfig::Dropbox { .. }
            | coven::StorageConfig::OneDrive { .. }
            | coven::StorageConfig::CloudKit { .. }
            | coven::StorageConfig::StorageService { .. } => Self::Cloud(location.provider()),
        })
    }
}

/// The state, named.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The computer with this name keeps the library and does not answer.
    WaitingForComputer(String),
    /// The system refuses bae the local network, and the computer that keeps
    /// the library has not answered over the internet.
    LocalNetworkOff,
    /// No device can connect to this computer, which keeps the library.
    NotReachable,
    UpdateNeeded,
    /// Signed out of the provider; an S3 library has no sign-in, so its key
    /// was not accepted.
    SignedOut(CloudProvider),
    DeviceNeedsReset,
    /// Another of the person's devices made a new restore code, which
    /// replaced the keys this device holds: sync stays stopped until the
    /// person scans the new code.
    NewRestoreCode,
    /// Storage refuses this device the library: the cloud, or the shared copy
    /// on the computer that keeps the library.
    NoAccess {
        shared_copy: bool,
    },
    /// The library is gone from storage: from the cloud, or the shared copy
    /// from the computer that keeps the library.
    FolderMissing {
        shared_copy: bool,
    },
    ClockWrong,
    RemovedFromTheLibrary,
    /// The cloud, or the computer with this name, has no space left.
    StorageFull(Option<String>),
    /// bae cloud takes no new music for the library.
    UploadsStopped,
    SyncFailed,
}

/// Why a state is what it is, in words.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncCauseLine {
    /// The library's folder, bucket, zone or shared copy is gone.
    FolderMissing(StoredAt),
    /// This device needs a copy of the library that another device has yet to
    /// save, and nothing comes in or goes out until one does.
    AwaitingFreshCopy,
    /// The provider gave no response.
    Offline {
        /// Changes or files wait on this device to go out.
        unsent_changes: bool,
    },
    /// The computer that keeps the library has not answered since `since`.
    ComputerNotReached {
        computer: String,
        /// When sync last finished; none before it did.
        since: Option<SystemTime>,
        /// Changes or files wait on this device to go out.
        unsent_changes: bool,
    },
    /// bae cannot look for the computer that keeps the library on the local
    /// network, since the system refuses bae that network.
    LocalNetworkOff {
        computer: String,
    },
    /// Devices cannot connect to this computer, which keeps the library.
    NotReachable,
    /// The last try failed in a way that clears by itself, and sync tries
    /// again at `at`.
    Retrying {
        stored_at: StoredAt,
        at: SystemTime,
    },
    /// The provider asked every request to wait until `until`.
    ProviderWait {
        stored_at: StoredAt,
        until: SystemTime,
    },
    UpdateBae,
    /// The account is signed in to the provider and may not use the library,
    /// or the shared copy can't be read or changed on the computer that keeps
    /// it.
    NoAccess(StoredAt),
    /// The provider refuses requests because this device's clock is off.
    ClockWrong,
    /// This device is no longer in the library.
    Removed(Removal),
    /// Storage has no space left.
    StorageFull(StoredAt),
    /// The library uses the amount of storage that it has at bae cloud, which
    /// refuses new music and still takes changes and covers.
    BaeCloudFull,
    /// The library's amount of storage at bae cloud has ended, which refuses new
    /// music as a full amount does.
    BaeCloudClosed,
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
    /// Storage refused a request, told as it told it.
    ProviderError {
        stored_at: StoredAt,
        /// The provider's words; none when coven's record kept none.
        detail: Option<String>,
    },
    /// Some of the library's data where it is stored is damaged.
    DataDamaged(StoredAt),
    /// Any other pending condition, in the words of its pending record.
    Pending(PendingReason),
    /// A failure told as its category line: why the last start failed, or
    /// how the last pass failed.
    Failure(UiError),
}

/// Why this device needs a reset from storage.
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
    /// Let bae use the local network, in the system's settings.
    TurnOnLocalNetwork,
    /// Load the library on this device again from where it is stored.
    ResetDevice(SyncResetCause, StoredAt),
    /// Open the restore screen for the person's new restore code, after
    /// another of their devices made it. It loads the library on this device
    /// again from where it is stored.
    EnterRestoreCode(StoredAt),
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
    /// red) or that waits for the computer that keeps the library.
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

    fn fixed_by(mut self, fix: impl Into<Option<SyncFix>>) -> Self {
        self.fix = fix.into();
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
        if matches!(shown.tone, SyncTone::Warning | SyncTone::Danger)
            || matches!(shown.status, SyncStatusWord::WaitingForComputer(_))
        {
            shown.last_synced = self.coven.last_synced;
        }
        shown
    }

    /// The state to show, except that no device can connect to this computer
    /// where sync has no problem of its own: sync goes on with the shared copy
    /// here, so its problem is the one to say.
    fn shown_state(&self) -> SyncShown {
        let shown = self.sync_shown();
        let ordinary = matches!(shown.tone, SyncTone::Neutral | SyncTone::Success)
            || matches!(shown.status, SyncStatusWord::WaitingToSync);
        let setting_up = shown.status == SyncStatusWord::SettingUpStorage;
        if self.barriers.unreachable && ordinary && !setting_up {
            return SyncShown::new(SyncStatusWord::NotReachable, SyncTone::Warning)
                .because(SyncCauseLine::NotReachable);
        }
        shown
    }

    /// What coven's state and a storage setup show.
    fn sync_shown(&self) -> SyncShown {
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
            SyncState::ComputerNotReached { unsent, .. } => self.not_reached(unsent),
            SyncState::SignedOut { provider, cause } => self.signed_out(*provider, cause.as_ref()),
            SyncState::NoAccess(_) => {
                SyncShown::new(W::NoAccess { shared_copy: self.kept_by.is_some() }, T::Danger)
                    .because(self.stored_at().map(SyncCauseLine::NoAccess))
                    .fixed_by(self.storage_fix())
            }
            SyncState::StorageFull(cause) => self.storage_full(cause),
            SyncState::FolderMissing(_) => {
                SyncShown::new(W::FolderMissing { shared_copy: self.kept_by.is_some() }, T::Danger)
                    .because(self.stored_at().map(SyncCauseLine::FolderMissing))
                    .fixed_by(self.storage_fix())
            }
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
                    .fixed_by(self.stored_at().map(SyncFix::EnterRestoreCode))
            }
            SyncState::NeedsReset {
                reason: ResetReason::Replaced | ResetReason::DeviceIdInUse,
                ..
            } => SyncShown::new(W::DeviceNeedsReset, T::Danger)
                .because(SyncCauseLine::DeviceReplaced)
                .fixed_by(self.reset_fix(SyncResetCause::Replaced)),
            // A retry reads the same damaged bytes, so only a reset gets
            // past them.
            SyncState::Failed(cause) => match self.failure_cause(cause) {
                damaged @ SyncCauseLine::DataDamaged(_) => {
                    SyncShown::new(W::DeviceNeedsReset, T::Danger)
                        .because(damaged)
                        .fixed_by(self.reset_fix(SyncResetCause::DataDamaged))
                }
                line => SyncShown::new(W::SyncFailed, T::Danger)
                    .because(line)
                    .fixed_by(self.failure_fix(cause)),
            },
        }
    }

    /// The computer that keeps the library did not answer. A system that
    /// refuses bae the local network is a reason that the person can end.
    fn not_reached(&self, unsent: &coven::UnsentWork) -> SyncShown {
        let computer = match &self.kept_by {
            Some(KeptBy::Another(computer)) => computer.name.clone(),
            // coven gives this state to the other devices of a library that a
            // computer keeps.
            Some(KeptBy::ThisComputer) | None => {
                return SyncShown::new(SyncStatusWord::Offline, SyncTone::Warning)
                    .because(SyncCauseLine::Offline { unsent_changes: !unsent.is_empty() })
            }
        };
        if self.barriers.local_network_refused {
            return SyncShown::new(SyncStatusWord::LocalNetworkOff, SyncTone::Warning)
                .because(SyncCauseLine::LocalNetworkOff { computer })
                .fixed_by(SyncFix::TurnOnLocalNetwork);
        }
        let line = SyncCauseLine::ComputerNotReached {
            computer: computer.clone(),
            since: self.coven.last_synced,
            unsent_changes: !unsent.is_empty(),
        };
        SyncShown::new(SyncStatusWord::WaitingForComputer(computer), SyncTone::Neutral)
            .because(line)
            .fixed_by(SyncFix::RetryNow)
    }

    /// Storage has no space left. On the computer that keeps the library that
    /// is its own full disk.
    fn storage_full(&self, cause: &SyncCause) -> SyncShown {
        use SyncStatusWord as W;
        // At the other two limits the changes wait too, as at a full provider.
        match reached_limit(cause) {
            Some(StorageLimit::Amount) => {
                return SyncShown::new(W::StorageFull(None), SyncTone::Warning)
                    .because(SyncCauseLine::BaeCloudFull)
                    .fixed_by(self.retry_fix())
            }
            Some(StorageLimit::Ended) => {
                return SyncShown::new(W::UploadsStopped, SyncTone::Warning)
                    .because(SyncCauseLine::BaeCloudClosed)
                    .fixed_by(self.retry_fix())
            }
            Some(StorageLimit::BoundFiles | StorageLimit::SyncObjects) | None => {}
        }
        match self.stored_at() {
            Some(StoredAt::ThisComputer) => SyncShown::new(W::SyncFailed, SyncTone::Danger)
                .because(SyncCauseLine::DeviceDiskFull)
                .fixed_by(self.retry_fix()),
            stored_at => {
                let computer = match &stored_at {
                    Some(StoredAt::Computer(name)) => Some(name.clone()),
                    _ => None,
                };
                SyncShown::new(W::StorageFull(computer), SyncTone::Danger)
                    .because(stored_at.map(SyncCauseLine::StorageFull))
                    .fixed_by(self.full_storage_fix())
            }
        }
    }

    /// The reset from where the library is stored; none while no location is
    /// recorded, since there is nothing to load it from.
    fn reset_fix(&self, cause: SyncResetCause) -> Option<SyncFix> {
        self.stored_at().map(|from| SyncFix::ResetDevice(cause, from))
    }

    /// The fix of storage that refuses the library or has lost it: the person
    /// connects the cloud again, and a computer's folder takes no sign-in.
    fn storage_fix(&self) -> SyncFix {
        if self.kept_by.is_some() {
            self.retry_fix()
        } else {
            SyncFix::Reconnect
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
            // The shared copy is on this computer, so what failed is here too.
            SyncWait::Retrying { .. } if self.kept_by == Some(KeptBy::ThisComputer) => {
                amber.because(SyncCauseLine::BaeProblemOnDevice).fixed_by(SyncFix::RetryNow)
            }
            SyncWait::Retrying { at } => amber
                .because(
                    self.stored_at()
                        .map(|stored_at| SyncCauseLine::Retrying { stored_at, at: *at }),
                )
                .fixed_by(SyncFix::RetryNow),
            SyncWait::CoolingDown { until } => amber.because(
                self.stored_at()
                    .map(|stored_at| SyncCauseLine::ProviderWait { stored_at, until: *until }),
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
            // No provider signs in here: the keys that this device connects
            // with, or the computer's own, are gone from its keychain.
            CloudProvider::OwnComputer | CloudProvider::StorageService => {
                return SyncShown::new(SyncStatusWord::SyncFailed, SyncTone::Danger)
                    .because(SyncCauseLine::DeviceKeysUnreadable)
                    .fixed_by(SyncFix::Reconnect)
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
                | StatusFailure::MemberKeysReplaced { .. }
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

    /// A storage failure no state names, as storage told it. On the computer
    /// that keeps the library it is bae's own.
    fn storage_cause(&self, failure: coven::StorageFailure, error: &str) -> SyncCauseLine {
        match self.stored_at() {
            Some(StoredAt::ThisComputer) => SyncCauseLine::BaeProblemOnDevice,
            Some(stored_at) => {
                SyncCauseLine::ProviderError { stored_at, detail: Some(error.to_string()) }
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
            PendingReason::Refused(_) => match self.stored_at() {
                Some(stored_at) => SyncCauseLine::DataDamaged(stored_at),
                None => SyncCauseLine::Pending(reason.clone()),
            },
            PendingReason::Failed(LocalFailure::DiskFull) => SyncCauseLine::DeviceDiskFull,
            PendingReason::Failed(LocalFailure::DiskDenied) => SyncCauseLine::DeviceDiskDenied,
            PendingReason::Failed(LocalFailure::DiskOther | LocalFailure::FileTooLarge) => {
                SyncCauseLine::BaeProblemOnDevice
            }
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
                match self.stored_at() {
                    Some(StoredAt::ThisComputer) => SyncCauseLine::BaeProblemOnDevice,
                    stored_at => SyncCauseLine::ProviderError {
                        stored_at: stored_at.unwrap_or(StoredAt::Cloud(*provider)),
                        detail: detail.map(str::to_string),
                    },
                }
            }
            PendingReason::Cleanup { cleanup, .. } => self.reason_cause(cleanup, detail),
            other => SyncCauseLine::Pending(other.clone()),
        }
    }
}

/// The limit of a storage service that the failure in `cause` names.
fn reached_limit(cause: &SyncCause) -> Option<StorageLimit> {
    use coven::{LastPass, StatusFailure};
    let reason = match cause {
        SyncCause::Pending(record) => &record.reason,
        SyncCause::Pass(LastPass::Blocked { reason, .. }) => reason,
        SyncCause::Pass(LastPass::Failed { failure, .. }) => match failure {
            StatusFailure::Operation(record) | StatusFailure::Audience(record) => &record.reason,
            StatusFailure::Storage(failure) => return limit_of(failure),
            StatusFailure::UpdateRequired(_)
            | StatusFailure::Removed(_)
            | StatusFailure::DeviceIdInUse(_)
            | StatusFailure::MemberKeysReplaced { .. }
            | StatusFailure::Other => return None,
        },
        SyncCause::Pass(LastPass::Offline { .. } | LastPass::Synced) => return None,
    };
    match reason {
        PendingReason::Storage { failure, .. } => limit_of(failure),
        _ => None,
    }
}

fn limit_of(failure: &coven::StorageFailure) -> Option<StorageLimit> {
    match failure {
        coven::StorageFailure::StorageFull(full) => Some(full.limit),
        _ => None,
    }
}

#[cfg(test)]
#[path = "sync_shown_tests.rs"]
mod tests;
