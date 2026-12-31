use super::super::*;

/// The color a sync state reads in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncTone {
    Neutral,
    Success,
    Warning,
    Danger,
}

/// Why a sync state is what it is. Most causes are a catalog message, whose
/// arguments are the message's own; a cause that names a moment sync waits
/// for also carries a countdown to it, the line under the message. The causes
/// that name the device (its disk, its saved keys, its library, its network,
/// its clock, its access, its removal, its replacement, its restore from a new
/// restore code, the changes it keeps) are worded by each platform in its own
/// terms ("this Mac" and the keychain, "this device").
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeSyncCause {
    Message {
        message: BridgeMessage,
        countdown: Option<BridgeCountdown>,
    },
    /// This device needs a copy of the library that another of the person's
    /// devices has yet to save, and nothing comes in or goes out until one
    /// does.
    AwaitingFreshCopy,
    /// The provider gave no response.
    Offline {
        /// Changes or files wait on this device to go out.
        unsent_changes: bool,
    },
    /// The account is signed in to the provider and may not use the library.
    NoAccess {
        provider: BridgeCloudProvider,
    },
    /// The provider refuses requests because this device's clock is off.
    ClockWrong,
    /// An admin removed this device, or its person, from the library.
    Removed {
        removal: BridgeSyncRemoval,
    },
    /// The disk on this device is full.
    DeviceDiskFull,
    /// The keys bae saved on this device couldn't be read.
    DeviceKeysUnreadable,
    /// bae ran into a problem on this device. bae retries it by itself, except a
    /// migration that can't run over the library's rows, which it tries again
    /// when it starts.
    BaeProblemOnDevice,
    /// Another copy of bae replaced this device in the library, or uses its
    /// device id.
    DeviceReplaced,
    /// Another of the person's devices made a new restore code: entering it
    /// restores the library on this device, and the restore discards what
    /// this device has not sent.
    EnterNewRestoreCode {
        /// "You made the new code on your iPhone", in core's words, when the
        /// code was made on one of the person's own devices.
        made_on: Option<BridgeMessage>,
    },
    /// This device is signed out of the provider, so the changes it made
    /// stay on it until the person signs in again from bae. An S3 library
    /// has no sign-in: its storage refuses the access key.
    SignedOut {
        provider: BridgeCloudProvider,
    },
    /// iCloud refuses the account, so the changes this device made stay on it
    /// until the person signs in to iCloud in the system's settings.
    ICloudAccountRefused,
}

/// What an admin removed from the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncRemoval {
    /// This device. A device whose join the library refused was never in it,
    /// and is worded as a removed one.
    Device,
    /// The person, and so each of their devices.
    Member,
}

/// Why this device needs a reset from the cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncResetCause {
    /// Another installation replaced this one, or uses its device id.
    Replaced,
    /// coven refuses data as damaged.
    DataDamaged,
}

/// What the person can do about a sync state. The button's words are the
/// platform's own.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSyncFix {
    RetryNow,
    /// Start sync again: after a start that failed, or to try again a
    /// failure sync holds until the person has fixed its cause.
    Reconnect,
    CheckForUpdates,
    /// Sign in from bae and reconnect the location: Dropbox, OneDrive, and
    /// iCloud on a device that holds no sign-in for it.
    SignIn {
        provider: BridgeCloudProvider,
    },
    EnterAccessKey,
    /// iCloud signs in and manages its space in the system's settings.
    OpenSystemSettings,
    ResetDevice {
        cause: BridgeSyncResetCause,
    },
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
        Self {
            status_key: status_key(shown.status).to_string(),
            short_status_key: short_status_key(shown.status).to_string(),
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

/// The name a provider goes by in a sentence, the same in every language.
fn provider_name(provider: coven::CloudProvider) -> &'static str {
    match provider {
        coven::CloudProvider::S3 => "S3",
        coven::CloudProvider::Dropbox => "Dropbox",
        coven::CloudProvider::OneDrive => "OneDrive",
        coven::CloudProvider::CloudKit => "iCloud",
    }
}

/// The sentence under `key` naming the provider. An S3 library reads "your
/// S3 service" where the others name theirs, a phrase each language
/// translates, so its sentence has a key of its own and takes no name.
fn provider_message(key: &str, provider: coven::CloudProvider) -> BridgeMessage {
    match provider {
        coven::CloudProvider::S3 => BridgeMessage { key: format!("{key}_s3"), args: Vec::new() },
        coven::CloudProvider::Dropbox
        | coven::CloudProvider::OneDrive
        | coven::CloudProvider::CloudKit => BridgeMessage {
            key: key.to_string(),
            args: vec![BridgeMessageArg::new("provider", provider_name(provider).into())],
        },
    }
}

/// The catalog key of the sentence saying the library is gone from the
/// provider.
fn folder_missing_key(provider: coven::CloudProvider) -> &'static str {
    match provider {
        coven::CloudProvider::S3 => "core.sync.cause.folder_missing_s3",
        coven::CloudProvider::Dropbox => "core.sync.cause.folder_missing_dropbox",
        coven::CloudProvider::OneDrive => "core.sync.cause.folder_missing_onedrive",
        coven::CloudProvider::CloudKit => "core.sync.cause.folder_missing_icloud",
    }
}

impl BridgeSyncCause {
    pub fn from_core(cause: bae_sync_status::SyncCauseLine) -> Self {
        use bae_sync_status::SyncCauseLine as C;
        let plain = |key: &str| BridgeMessage { key: key.to_string(), args: Vec::new() };
        let mut countdown = None;
        let message = match cause {
            C::FolderMissing(provider) => plain(folder_missing_key(provider)),
            C::AwaitingFreshCopy => return Self::AwaitingFreshCopy,
            C::Offline { unsent_changes } => return Self::Offline { unsent_changes },
            C::Retrying { provider, at } => {
                countdown = Some(BridgeCountdown {
                    key: "core.sync.cause.retrying.countdown".to_string(),
                    until: at,
                });
                provider_message("core.sync.cause.retrying", provider)
            }
            C::ProviderWait { provider, until } => {
                countdown = Some(BridgeCountdown {
                    key: "core.sync.cause.provider_wait.countdown".to_string(),
                    until,
                });
                provider_message("core.sync.cause.provider_wait", provider)
            }
            C::UpdateBae => plain("core.sync.cause.update_bae"),
            C::NoAccess(provider) => {
                return Self::NoAccess { provider: BridgeCloudProvider::from_core(provider) }
            }
            C::ClockWrong => return Self::ClockWrong,
            C::Removed(removal) => {
                let removal = match removal {
                    coven::Removal::Device | coven::Removal::NeverAdmitted => {
                        BridgeSyncRemoval::Device
                    }
                    coven::Removal::Member => BridgeSyncRemoval::Member,
                };
                return Self::Removed { removal };
            }
            C::StorageFull(provider) => provider_message("core.sync.cause.storage_full", provider),
            C::FileMissingOrChanged => plain("core.sync.cause.file_changed"),
            C::DeviceDiskFull => return Self::DeviceDiskFull,
            C::DeviceReplaced => return Self::DeviceReplaced,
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
            C::SignedOut(provider) => {
                return Self::SignedOut { provider: BridgeCloudProvider::from_core(provider) }
            }
            C::ICloudAccountRefused => return Self::ICloudAccountRefused,
            C::ProviderError { provider, detail: Some(detail) } => {
                let mut message = provider_message("core.sync.cause.provider_error", provider);
                message.args.push(BridgeMessageArg::new("detail", detail));
                message
            }
            C::ProviderError { provider, detail: None } => {
                provider_message("core.sync.cause.provider_error_no_detail", provider)
            }
            C::DataDamaged => plain("core.sync.cause.data_damaged"),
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
            F::ResetDevice(cause) => {
                use bae_sync_status::SyncResetCause as R;
                let cause = match cause {
                    R::Replaced => BridgeSyncResetCause::Replaced,
                    R::DataDamaged => BridgeSyncResetCause::DataDamaged,
                };
                Self::ResetDevice { cause }
            }
            F::EnterRestoreCode => Self::EnterRestoreCode,
            F::RemoveFromThisDevice => Self::RemoveFromThisDevice,
            F::OpenInBrowser(folder) => {
                Self::OpenInBrowser { folder: BridgeFolderLabel::from_core(folder) }
            }
        }
    }
}

/// The catalog key of the state's words where room is short.
fn short_status_key(word: bae_sync_status::SyncStatusWord) -> &'static str {
    match word {
        bae_sync_status::SyncStatusWord::SignedOut(_) => "core.sync.status.signed_out",
        _ => status_key(word),
    }
}

/// The catalog key of the state's words.
fn status_key(word: bae_sync_status::SyncStatusWord) -> &'static str {
    use bae_sync_status::SyncStatusWord as W;
    match word {
        W::NotSynced => "core.sync.status.not_synced",
        W::SettingUpStorage => "core.sync.setting_up_storage",
        W::Syncing => "core.sync.syncing",
        W::WaitingToSync => "core.sync.status.waiting_to_sync",
        W::Synced => "core.sync.synced",
        W::OfflineWithUnsentChanges => "core.sync.status.offline_unsent",
        W::Offline => "core.sync.offline",
        W::UpdateNeeded => "core.sync.status.update_needed",
        W::SignedOut(provider) => BridgeCloudProvider::from_core(provider).signed_out_key(),
        W::DeviceNeedsReset => "core.sync.status.device_needs_reset",
        W::NewRestoreCode => "core.sync.status.new_restore_code",
        W::NoAccess => "core.sync.status.no_access",
        W::FolderMissing => "core.sync.status.folder_missing",
        W::ClockWrong => "core.sync.status.clock_wrong",
        W::RemovedFromTheLibrary => "core.sync.status.removed",
        W::StorageFull => "core.sync.status.storage_full",
        W::SyncFailed => "core.sync.failed",
    }
}
