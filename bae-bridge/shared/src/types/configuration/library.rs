use super::super::*;
use bae_sync_status::StoredAt;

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
/// restore code, the changes it keeps, the library's shared copy on it) are
/// worded by each platform in its own terms ("this Mac" and the keychain,
/// "this device").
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
    /// The computer that keeps the library does not answer. The line opens
    /// with core's sentences, `core.sync.cause.computer_not_reached` with the
    /// computer and the moment as the app words it, or
    /// `core.sync.cause.computer_never_reached` with the computer alone, and
    /// closes with `core.sync.cause.unsent_until_it_answers` while changes
    /// wait. The app says between them what this device plays meanwhile.
    ComputerNotReached {
        computer: String,
        /// When the computer last answered; none before it ever did.
        since: Option<std::time::SystemTime>,
        /// Changes or files wait on this device to go out.
        unsent_changes: bool,
    },
    /// The system refuses bae the local network, so bae cannot look there for
    /// the computer that keeps the library: `core.sync.cause.local_network_off`,
    /// then where this system turns it on.
    LocalNetworkOff {
        computer: String,
    },
    /// No device can connect to this computer, which keeps the library.
    NotReachable,
    /// The library's shared copy is gone from this computer, which keeps the
    /// library.
    SharedCopyMissing,
    /// The system refuses bae the library's shared copy on this computer,
    /// which keeps the library.
    SharedCopyRefused,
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

/// Why this device needs a reset from storage.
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
    /// Let bae use the local network, in the system's settings.
    TurnOnLocalNetwork,
    ResetDevice {
        cause: BridgeSyncResetCause,
        /// The button's words, which name where the library is loaded from
        /// again ("Reset from cloud…", "Reset from Ana's Mac…").
        words: BridgeMessage,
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
    /// The state's words. The platform looks them up itself; it never asks the
    /// bridge for them, so a screen renders without the native library loaded.
    pub status: BridgeMessage,
    /// The state's words where room is short, such as the Mac settings
    /// sidebar's Library item: the same as `status`, except that a sign-out
    /// says only Signed out, without the provider the Sync page names.
    pub short_status: BridgeMessage,
    pub tone: BridgeSyncTone,
    pub cause: Option<BridgeSyncCause>,
    pub fix: Option<BridgeSyncFix>,
    /// When sync last finished, under a state that is a problem or that waits
    /// for the computer that keeps the library, never under Synced.
    pub last_synced: Option<std::time::SystemTime>,
}

impl BridgeSyncShown {
    pub fn from_core(shown: bae_sync_status::SyncShown) -> Self {
        Self {
            short_status: short_status(&shown.status),
            status: status(shown.status),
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

/// The core words under `key` that name the computer keeping the library.
fn about_computer(key: &str, computer: String) -> BridgeMessage {
    BridgeMessage { key: key.to_string(), args: vec![BridgeMessageArg::new("computer", computer)] }
}

/// The sentence under `key` naming where the library is stored: the cloud
/// provider, by the name it has in every language, or the computer that keeps
/// the library. An S3 library reads "your S3 service" where the others name
/// theirs, a phrase each language translates, so its sentence has a key of its
/// own and takes no name. None on the computer that keeps the library, whose
/// storage is a folder of bae's own.
fn storage_message(key: &str, stored_at: StoredAt) -> Option<BridgeMessage> {
    let name = match stored_at {
        StoredAt::Cloud(coven::CloudProvider::S3) => {
            return Some(BridgeMessage::plain(&format!("{key}_s3")))
        }
        StoredAt::Cloud(coven::CloudProvider::Dropbox) => "Dropbox".to_string(),
        StoredAt::Cloud(coven::CloudProvider::OneDrive) => "OneDrive".to_string(),
        StoredAt::Cloud(coven::CloudProvider::CloudKit) => "iCloud".to_string(),
        StoredAt::Computer(name) => name,
        StoredAt::ThisComputer | StoredAt::Cloud(coven::CloudProvider::OwnComputer) => return None,
    };
    Some(BridgeMessage {
        key: key.to_string(),
        args: vec![BridgeMessageArg::new("provider", name)],
    })
}

impl BridgeSyncCause {
    pub fn from_core(cause: bae_sync_status::SyncCauseLine) -> Self {
        use bae_sync_status::SyncCauseLine as C;
        use coven::CloudProvider as P;
        let mut countdown = None;
        let message = match cause {
            C::FolderMissing(stored_at) => match stored_at {
                StoredAt::Cloud(P::S3) => BridgeMessage::plain("core.sync.cause.folder_missing_s3"),
                StoredAt::Cloud(P::Dropbox) => {
                    BridgeMessage::plain("core.sync.cause.folder_missing_dropbox")
                }
                StoredAt::Cloud(P::OneDrive) => {
                    BridgeMessage::plain("core.sync.cause.folder_missing_onedrive")
                }
                StoredAt::Cloud(P::CloudKit) => {
                    BridgeMessage::plain("core.sync.cause.folder_missing_icloud")
                }
                StoredAt::Computer(computer) => {
                    about_computer("core.sync.cause.shared_copy_missing", computer)
                }
                StoredAt::ThisComputer | StoredAt::Cloud(P::OwnComputer) => {
                    return Self::SharedCopyMissing
                }
            },
            C::AwaitingFreshCopy => return Self::AwaitingFreshCopy,
            C::Offline { unsent_changes } => return Self::Offline { unsent_changes },
            C::ComputerNotReached { computer, since, unsent_changes } => {
                return Self::ComputerNotReached { computer, since, unsent_changes }
            }
            C::LocalNetworkOff { computer } => return Self::LocalNetworkOff { computer },
            C::NotReachable => return Self::NotReachable,
            C::Retrying { stored_at, at } => {
                countdown = Some(BridgeCountdown {
                    key: "core.sync.cause.retrying.countdown".to_string(),
                    until: at,
                });
                match storage_message("core.sync.cause.retrying", stored_at) {
                    Some(message) => message,
                    None => return Self::BaeProblemOnDevice,
                }
            }
            C::ProviderWait { stored_at, until } => {
                countdown = Some(BridgeCountdown {
                    key: "core.sync.cause.provider_wait.countdown".to_string(),
                    until,
                });
                match storage_message("core.sync.cause.provider_wait", stored_at) {
                    Some(message) => message,
                    None => return Self::BaeProblemOnDevice,
                }
            }
            C::UpdateBae => BridgeMessage::plain("core.sync.cause.update_bae"),
            C::NoAccess(stored_at) => match stored_at {
                StoredAt::Computer(computer) => {
                    about_computer("core.sync.cause.shared_copy_refused", computer)
                }
                StoredAt::ThisComputer | StoredAt::Cloud(P::OwnComputer) => {
                    return Self::SharedCopyRefused
                }
                StoredAt::Cloud(provider @ (P::S3 | P::Dropbox | P::OneDrive | P::CloudKit)) => {
                    return Self::NoAccess { provider: BridgeCloudProvider::from_core(provider) }
                }
            },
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
            C::StorageFull(StoredAt::Computer(computer)) => {
                about_computer("core.sync.cause.computer_full", computer)
            }
            C::StorageFull(stored_at) => {
                match storage_message("core.sync.cause.storage_full", stored_at) {
                    Some(message) => message,
                    None => return Self::DeviceDiskFull,
                }
            }
            C::FileMissingOrChanged => BridgeMessage::plain("core.sync.cause.file_changed"),
            C::DeviceDiskFull => return Self::DeviceDiskFull,
            C::DeviceReplaced => return Self::DeviceReplaced,
            C::DeviceDiskDenied => BridgeMessage::plain("core.sync.cause.disk_denied"),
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
            C::ProviderError { stored_at, detail } => {
                let key = match &detail {
                    Some(_) => "core.sync.cause.provider_error",
                    None => "core.sync.cause.provider_error_no_detail",
                };
                let Some(mut message) = storage_message(key, stored_at) else {
                    return Self::BaeProblemOnDevice;
                };
                message.args.extend(detail.map(|detail| BridgeMessageArg::new("detail", detail)));
                message
            }
            C::DataDamaged(Some(StoredAt::Computer(computer))) => {
                about_computer("core.sync.cause.data_damaged_on_computer", computer)
            }
            C::DataDamaged(Some(StoredAt::ThisComputer | StoredAt::Cloud(P::OwnComputer))) => {
                BridgeMessage::plain("core.sync.cause.data_damaged_in_shared_copy")
            }
            C::DataDamaged(None | Some(StoredAt::Cloud(_))) => {
                BridgeMessage::plain("core.sync.cause.data_damaged")
            }
            C::Pending(reason) => {
                BridgeMessage::plain(&BridgePendingReason::from_core(reason, None).key)
            }
            C::Failure(error) => match crate::BridgeError::from_core(error) {
                BridgeError::Diagnostic { category, .. } => {
                    BridgeMessage::plain(&bridge_error_category_key(category))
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
            F::TurnOnLocalNetwork => Self::TurnOnLocalNetwork,
            F::ResetDevice(cause, stored_at) => {
                use bae_sync_status::SyncResetCause as R;
                let cause = match cause {
                    R::Replaced => BridgeSyncResetCause::Replaced,
                    R::DataDamaged => BridgeSyncResetCause::DataDamaged,
                };
                let words = match stored_at {
                    Some(StoredAt::Computer(computer)) => {
                        about_computer("core.sync.reset_from_computer", computer)
                    }
                    Some(
                        StoredAt::ThisComputer | StoredAt::Cloud(coven::CloudProvider::OwnComputer),
                    ) => BridgeMessage::plain("core.sync.reset_from_shared_copy"),
                    None | Some(StoredAt::Cloud(_)) => {
                        BridgeMessage::plain("core.sync.reset_from_cloud")
                    }
                };
                Self::ResetDevice { cause, words }
            }
            F::EnterRestoreCode => Self::EnterRestoreCode,
            F::RemoveFromThisDevice => Self::RemoveFromThisDevice,
            F::OpenInBrowser(folder) => {
                Self::OpenInBrowser { folder: BridgeFolderLabel::from_core(folder) }
            }
        }
    }
}

/// The state's words where room is short.
fn short_status(word: &bae_sync_status::SyncStatusWord) -> BridgeMessage {
    match word {
        bae_sync_status::SyncStatusWord::SignedOut(_) => {
            BridgeMessage::plain("core.sync.status.signed_out")
        }
        other => status(other.clone()),
    }
}

/// The state's words.
fn status(word: bae_sync_status::SyncStatusWord) -> BridgeMessage {
    use bae_sync_status::SyncStatusWord as W;
    BridgeMessage::plain(match word {
        W::WaitingForComputer(computer) => {
            return about_computer("core.sync.status.waiting_for_computer", computer)
        }
        W::StorageFull(Some(computer)) => {
            return about_computer("core.sync.status.computer_full", computer)
        }
        W::NotSynced => "core.sync.status.not_synced",
        W::SettingUpStorage => "core.sync.setting_up_storage",
        W::Syncing => "core.sync.syncing",
        W::WaitingToSync => "core.sync.status.waiting_to_sync",
        W::Synced => "core.sync.synced",
        W::OfflineWithUnsentChanges => "core.sync.status.offline_unsent",
        W::Offline => "core.sync.offline",
        W::LocalNetworkOff => "core.sync.status.local_network_off",
        W::NotReachable => "core.sync.status.not_reachable",
        W::UpdateNeeded => "core.sync.status.update_needed",
        W::SignedOut(provider) => BridgeCloudProvider::from_core(provider).signed_out_key(),
        W::DeviceNeedsReset => "core.sync.status.device_needs_reset",
        W::NewRestoreCode => "core.sync.status.new_restore_code",
        W::NoAccess { shared_copy: false } => "core.sync.status.no_access",
        W::NoAccess { shared_copy: true } => "core.sync.status.no_access_shared_copy",
        W::FolderMissing { shared_copy: false } => "core.sync.status.folder_missing",
        W::FolderMissing { shared_copy: true } => "core.sync.status.shared_copy_missing",
        W::ClockWrong => "core.sync.status.clock_wrong",
        W::RemovedFromTheLibrary => "core.sync.status.removed",
        W::StorageFull(None) => "core.sync.status.storage_full",
        W::SyncFailed => "core.sync.failed",
    })
}
