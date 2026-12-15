use super::super::*;

/// The color a sync state reads in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncTone {
    Neutral,
    Success,
    Warning,
    Danger,
}

/// The sync state, named; `key` gives its words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncStatusWord {
    /// No storage is set up on this device. The Mac makes libraries; a
    /// phone joins one, so it never reads this.
    NotSynced,
    /// A storage setup runs: its call's, or one past its point of no return
    /// that sync's connection finishes.
    SettingUpStorage,
    Syncing,
    WaitingToSync,
    Synced,
    OfflineWithUnsentChanges,
    Offline,
    UpdateNeeded,
    SignedOutOfDropbox,
    SignedOutOfOneDrive,
    SignedOutOfICloud,
    /// S3 storage refuses the access key this device signs in with.
    SignedOutOfS3,
    DeviceNeedsReset,
    /// Another of the person's devices made a new restore code; sync stays
    /// stopped until the person scans it.
    NewRestoreCode,
    NoAccess,
    FolderMissing,
    ClockWrong,
    RemovedFromTheLibrary,
    StorageFull,
    SyncFailed,
}

/// Why a sync state is what it is. Most causes are a catalog message, whose
/// arguments are the message's own; a cause that names a moment sync waits
/// for also carries a countdown to it, the line under the message. The causes
/// that name the device (its disk, its saved keys, its library, its restore
/// from a new restore code, the changes it keeps) are worded by each platform
/// in its own terms ("this Mac" and the keychain, "this device").
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSyncCause {
    Message {
        message: BridgeMessage,
        countdown: Option<BridgeCountdown>,
    },
    /// The disk on this device is full.
    DeviceDiskFull,
    /// The keys bae saved on this device couldn't be read.
    DeviceKeysUnreadable,
    /// bae ran into a problem on this device that it retries by itself.
    BaeProblemOnDevice,
    /// Another of the person's devices made a new restore code: entering it
    /// restores the library on this device, and the restore discards what
    /// this device has not sent.
    EnterNewRestoreCode {
        /// "You made the new code on your iPhone", in core's words, when the
        /// code was made on one of the person's own devices.
        made_on: Option<BridgeMessage>,
    },
    /// The changes this device made stay on it until it signs in again.
    ChangesStayOnDevice,
}

/// What the person can do about a sync state. The button's words are the
/// platform's own.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncFix {
    RetryNow,
    /// Start sync again after a start that failed.
    Reconnect,
    CheckForUpdates,
    /// Dropbox and OneDrive sign in from bae.
    SignIn {
        provider: BridgeCloudProvider,
    },
    EnterAccessKey,
    /// iCloud signs in from the system's settings.
    OpenSystemSettings,
    ResetDevice,
    /// Open the restore screen for the person's new restore code, after
    /// another of their devices made it.
    EnterRestoreCode,
    RemoveFromThisDevice,
    OpenInBrowser {
        folder: BridgeFolderLabel,
    },
}

/// The top block of the Sync page.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeSyncShown {
    pub status: BridgeSyncStatusWord,
    /// The catalog key of the state's words. The platform looks the words up
    /// itself; it never asks the bridge for them, so a screen renders without
    /// the native library loaded.
    pub status_key: String,
    /// The catalog key of the state's words where room is short, such as the
    /// Mac settings sidebar's Library item: the same as `status_key`, except
    /// that a sign-out says only Signed out, without the provider the Sync
    /// page names.
    pub short_status_key: String,
    pub tone: BridgeSyncTone,
    pub cause: Option<BridgeSyncCause>,
    pub fix: Option<BridgeSyncFix>,
    /// When sync last finished, under a state that is a problem, never
    /// under Synced.
    pub last_synced: Option<std::time::SystemTime>,
}

impl BridgeSyncShown {
    pub fn from_core(shown: bae_sync_status::SyncShown) -> Self {
        let status = BridgeSyncStatusWord::from_core(shown.status);
        Self {
            status_key: status.key().to_string(),
            short_status_key: status.short_key().to_string(),
            status,
            tone: match shown.tone {
                bae_sync_status::SyncTone::Neutral => BridgeSyncTone::Neutral,
                bae_sync_status::SyncTone::Success => BridgeSyncTone::Success,
                bae_sync_status::SyncTone::Warning => BridgeSyncTone::Warning,
                bae_sync_status::SyncTone::Danger => BridgeSyncTone::Danger,
            },
            cause: shown.cause.map(BridgeSyncCause::from_core),
            fix: shown.fix.map(BridgeSyncFix::from_core),
            last_synced: shown.last_synced,
        }
    }
}

impl BridgeSyncStatusWord {
    pub fn from_core(word: bae_sync_status::SyncStatusWord) -> Self {
        use bae_sync_status::SyncStatusWord as W;
        match word {
            W::NotSynced => Self::NotSynced,
            W::SettingUpStorage => Self::SettingUpStorage,
            W::Syncing => Self::Syncing,
            W::WaitingToSync => Self::WaitingToSync,
            W::Synced => Self::Synced,
            W::OfflineWithUnsentChanges => Self::OfflineWithUnsentChanges,
            W::Offline => Self::Offline,
            W::UpdateNeeded => Self::UpdateNeeded,
            W::SignedOut(coven::CloudProvider::Dropbox) => Self::SignedOutOfDropbox,
            W::SignedOut(coven::CloudProvider::OneDrive) => Self::SignedOutOfOneDrive,
            W::SignedOut(coven::CloudProvider::CloudKit) => Self::SignedOutOfICloud,
            W::SignedOut(coven::CloudProvider::S3) => Self::SignedOutOfS3,
            W::DeviceNeedsReset => Self::DeviceNeedsReset,
            W::NewRestoreCode => Self::NewRestoreCode,
            W::NoAccess => Self::NoAccess,
            W::FolderMissing => Self::FolderMissing,
            W::ClockWrong => Self::ClockWrong,
            W::RemovedFromTheLibrary => Self::RemovedFromTheLibrary,
            W::StorageFull => Self::StorageFull,
            W::SyncFailed => Self::SyncFailed,
        }
    }
}

/// The name a provider goes by in a sentence, the same in every language.
fn provider_name(provider: coven::CloudProvider) -> &'static str {
    match provider {
        coven::CloudProvider::S3 => "S3",
        coven::CloudProvider::Dropbox => "Dropbox",
        coven::CloudProvider::OneDrive => "OneDrive",
        coven::CloudProvider::CloudKit => "iCloud",
    }
}

impl BridgeSyncCause {
    pub fn from_core(cause: bae_sync_status::SyncCauseLine) -> Self {
        use bae_sync_status::SyncCauseLine as C;
        let plain = |key: &str| BridgeMessage { key: key.to_string(), args: Vec::new() };
        let mut countdown = None;
        let message = match cause {
            C::UploadFailedWillRetry => plain("core.sync.cause.upload_failed"),
            C::ProviderWait { provider, until } => {
                countdown = Some(BridgeCountdown {
                    key: "core.sync.cause.provider_wait.countdown".to_string(),
                    until,
                });
                BridgeMessage {
                    key: "core.sync.cause.provider_wait".to_string(),
                    args: vec![BridgeMessageArg::new("provider", provider_name(provider).into())],
                }
            }
            C::UpdateBae => plain("core.sync.cause.update_bae"),
            C::AskForAccess => plain("core.sync.cause.ask_for_access"),
            C::CheckTheClock => plain("core.error.storage.clock_skew"),
            C::OldCopy => plain("core.sync.cause.old_copy"),
            C::FreeStorageSpace => plain("core.sync.cause.free_space"),
            C::SignInToICloud => plain("core.sync.cause.sign_in_icloud"),
            C::FileMissingOrChanged => plain("core.sync.cause.file_changed"),
            C::DeviceDiskFull => return Self::DeviceDiskFull,
            C::DeviceDiskDenied => plain("core.sync.cause.disk_denied"),
            C::DeviceKeysUnreadable => return Self::DeviceKeysUnreadable,
            C::BaeProblemOnDevice => return Self::BaeProblemOnDevice,
            C::EnterNewRestoreCode { device } => {
                return Self::EnterNewRestoreCode {
                    made_on: device.map(|device| BridgeMessage {
                        key: "core.sync.cause.new_code_made_on".to_string(),
                        args: vec![BridgeMessageArg::new("device", device)],
                    }),
                }
            }
            C::ChangesStayOnDevice => return Self::ChangesStayOnDevice,
            C::ProviderError { provider, detail } => BridgeMessage {
                key: "core.sync.cause.provider_error".to_string(),
                args: vec![
                    BridgeMessageArg::new("provider", provider_name(provider).into()),
                    BridgeMessageArg::new("detail", detail),
                ],
            },
            C::ChangeDamaged => plain("core.sync.cause.change_damaged"),
            C::Pending(reason) => plain(&BridgePendingReason::from_core(reason, None).key),
            C::Failure(error) => match crate::BridgeError::from_core(error) {
                BridgeError::Diagnostic { category, .. } => {
                    plain(&bridge_error_category_key(category))
                }
                BridgeError::Cancelled
                | BridgeError::ShuttingDown
                | BridgeError::NotFound { .. } => return Self::BaeProblemOnDevice,
            },
        };
        Self::Message { message, countdown }
    }
}

impl BridgeSyncFix {
    pub fn from_core(fix: bae_sync_status::SyncFix) -> Self {
        use bae_sync_status::SyncFix as F;
        match fix {
            F::RetryNow => Self::RetryNow,
            F::Reconnect => Self::Reconnect,
            F::CheckForUpdates => Self::CheckForUpdates,
            F::SignIn(provider) => {
                Self::SignIn { provider: crate::BridgeCloudProvider::from_core(provider) }
            }
            F::EnterAccessKey => Self::EnterAccessKey,
            F::OpenSystemSettings => Self::OpenSystemSettings,
            F::ResetDevice => Self::ResetDevice,
            F::EnterRestoreCode => Self::EnterRestoreCode,
            F::RemoveFromThisDevice => Self::RemoveFromThisDevice,
            F::OpenInBrowser(folder) => {
                Self::OpenInBrowser { folder: BridgeFolderLabel::from_core(folder) }
            }
        }
    }
}

impl BridgeSyncStatusWord {
    /// The catalog key of the state's words where room is short.
    pub fn short_key(self) -> &'static str {
        match self {
            BridgeSyncStatusWord::SignedOutOfDropbox
            | BridgeSyncStatusWord::SignedOutOfOneDrive
            | BridgeSyncStatusWord::SignedOutOfICloud
            | BridgeSyncStatusWord::SignedOutOfS3 => "core.sync.status.signed_out",
            _ => self.key(),
        }
    }

    /// The catalog key of the state's words.
    pub fn key(self) -> &'static str {
        match self {
            BridgeSyncStatusWord::NotSynced => "core.sync.status.not_synced",
            BridgeSyncStatusWord::SettingUpStorage => "core.sync.setting_up_storage",
            BridgeSyncStatusWord::Syncing => "core.sync.syncing",
            BridgeSyncStatusWord::WaitingToSync => "core.sync.status.waiting_to_sync",
            BridgeSyncStatusWord::Synced => "core.sync.synced",
            BridgeSyncStatusWord::OfflineWithUnsentChanges => "core.sync.status.offline_unsent",
            BridgeSyncStatusWord::Offline => "core.sync.offline",
            BridgeSyncStatusWord::UpdateNeeded => "core.sync.status.update_needed",
            BridgeSyncStatusWord::SignedOutOfDropbox => {
                BridgeCloudProvider::Dropbox.signed_out_key()
            }
            BridgeSyncStatusWord::SignedOutOfOneDrive => {
                BridgeCloudProvider::OneDrive.signed_out_key()
            }
            BridgeSyncStatusWord::SignedOutOfICloud => {
                BridgeCloudProvider::CloudKit.signed_out_key()
            }
            BridgeSyncStatusWord::SignedOutOfS3 => BridgeCloudProvider::S3.signed_out_key(),
            BridgeSyncStatusWord::DeviceNeedsReset => "core.sync.status.device_needs_reset",
            BridgeSyncStatusWord::NewRestoreCode => "core.sync.status.new_restore_code",
            BridgeSyncStatusWord::NoAccess => "core.sync.status.no_access",
            BridgeSyncStatusWord::FolderMissing => "core.sync.status.folder_missing",
            BridgeSyncStatusWord::ClockWrong => "core.sync.status.clock_wrong",
            BridgeSyncStatusWord::RemovedFromTheLibrary => "core.sync.status.removed",
            BridgeSyncStatusWord::StorageFull => "core.sync.status.storage_full",
            BridgeSyncStatusWord::SyncFailed => "core.sync.failed",
        }
    }
}
