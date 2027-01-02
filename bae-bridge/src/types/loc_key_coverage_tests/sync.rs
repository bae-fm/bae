//! The keys of the sync status: each state's words, the causes that core words,
//! and the button that loads the library again from where it is stored. The
//! causes that name the device reach the apps as themselves.

use super::*;
use bae_sync_status::StoredAt as At;

fn computer() -> String {
    "Ana's Mac".to_string()
}

/// Every message that core words a sync status with.
pub(super) fn messages() -> Vec<BridgeMessage> {
    use bae_sync_status::SyncStatusWord as W;
    let mut messages = Vec::new();
    for status in [
        W::NotSynced,
        W::SettingUpStorage,
        W::Syncing,
        W::WaitingToSync,
        W::Synced,
        W::OfflineWithUnsentChanges,
        W::Offline,
        W::WaitingForComputer(computer()),
        W::LocalNetworkOff,
        W::NotReachable,
        W::UpdateNeeded,
        W::SignedOut(coven::CloudProvider::Dropbox),
        W::SignedOut(coven::CloudProvider::OneDrive),
        W::SignedOut(coven::CloudProvider::CloudKit),
        W::SignedOut(coven::CloudProvider::S3),
        W::DeviceNeedsReset,
        W::NewRestoreCode,
        W::NoAccess { shared_copy: false },
        W::NoAccess { shared_copy: true },
        W::FolderMissing { shared_copy: false },
        W::FolderMissing { shared_copy: true },
        W::ClockWrong,
        W::RemovedFromTheLibrary,
        W::StorageFull(None),
        W::StorageFull(Some(computer())),
        W::UploadsStopped,
        W::SyncFailed,
    ] {
        let shown = bae_bridge_shared::BridgeSyncShown::from_core(bae_sync_status::SyncShown {
            status,
            tone: bae_sync_status::SyncTone::Neutral,
            cause: None,
            fix: None,
            last_synced: None,
        });
        messages.push(shown.status);
        messages.push(shown.short_status);
    }
    for stored_at in
        [At::Cloud(coven::CloudProvider::S3), At::Computer(computer()), At::ThisComputer]
    {
        let from = bae_bridge_shared::BridgeStoredAt::from_core(stored_at);
        messages.extend([from.copy_reset_notice(), from.restore_warning()]);
        let bae_bridge_shared::BridgeResetWords {
            offer,
            question,
            running,
            failed,
            unfinished,
            finish,
            finish_question,
            data_damaged,
        } = bae_bridge_shared::bridge_reset_words(from);
        messages.extend([
            offer,
            question,
            running,
            failed,
            unfinished,
            finish,
            finish_question,
            data_damaged,
        ]);
    }
    messages.extend(sync_cause_messages());
    messages
}

/// Every cause a sync state gives, as a UI makes it messages: the cause's own,
/// then its countdown's, which takes the seconds left as its argument.
fn sync_cause_messages() -> Vec<BridgeMessage> {
    use bae_sync_status::SyncCauseLine as C;
    let s3 = || At::Cloud(coven::CloudProvider::S3);
    let dropbox = || At::Cloud(coven::CloudProvider::Dropbox);
    let other = || At::Computer(computer());
    [
        C::FolderMissing(s3()),
        C::FolderMissing(dropbox()),
        C::FolderMissing(At::Cloud(coven::CloudProvider::OneDrive)),
        C::FolderMissing(At::Cloud(coven::CloudProvider::CloudKit)),
        C::FolderMissing(At::Cloud(coven::CloudProvider::StorageService)),
        C::FolderMissing(other()),
        C::NoAccess(other()),
        C::Retrying { stored_at: dropbox(), at: std::time::UNIX_EPOCH },
        C::Retrying { stored_at: s3(), at: std::time::UNIX_EPOCH },
        C::ProviderWait { stored_at: dropbox(), until: std::time::UNIX_EPOCH },
        C::ProviderWait { stored_at: s3(), until: std::time::UNIX_EPOCH },
        C::UpdateBae,
        C::StorageFull(dropbox()),
        C::StorageFull(s3()),
        C::StorageFull(other()),
        C::BaeCloudFull,
        C::BaeCloudClosed,
        C::FileMissingOrChanged,
        C::DeviceDiskDenied,
        C::ProviderError {
            stored_at: dropbox(),
            detail: Some("Internal server error".to_string()),
        },
        C::ProviderError { stored_at: s3(), detail: Some("Internal server error".to_string()) },
        C::ProviderError { stored_at: dropbox(), detail: None },
        C::ProviderError { stored_at: s3(), detail: None },
        C::DataDamaged(s3()),
        C::DataDamaged(other()),
        C::DataDamaged(At::ThisComputer),
    ]
    .into_iter()
    .flat_map(|cause| {
        let BridgeSyncCause::Message { message, countdown } = BridgeSyncCause::from_core(cause)
        else {
            panic!("a cause with a catalog message is a Message");
        };
        let countdown = countdown.map(|countdown| BridgeMessage {
            key: countdown.key,
            args: vec![BridgeMessageArg { name: "seconds".to_string(), value: "42".into() }],
        });
        std::iter::once(message).chain(countdown)
    })
    .chain(new_code_made_on())
    .collect()
}

/// The sentence naming the device a new restore code was made on.
fn new_code_made_on() -> Option<BridgeMessage> {
    let cause =
        bae_sync_status::SyncCauseLine::EnterNewRestoreCode { device: Some("iPhone".into()) };
    match BridgeSyncCause::from_core(cause) {
        BridgeSyncCause::EnterNewRestoreCode { made_on } => made_on,
        other => panic!("a new restore code is its own cause, not {other:?}"),
    }
}

/// Each case is a removal and the bridge's value for it, which the platform
/// words.
macro_rules! removals {
    ($($name:ident: $removal:ident, $worded:ident;)*) => {
        $(
            #[test]
            fn $name() {
                let cause = bae_sync_status::SyncCauseLine::Removed(coven::Removal::$removal);
                assert_eq!(
                    BridgeSyncCause::from_core(cause),
                    BridgeSyncCause::Removed { removal: BridgeSyncRemoval::$worded }
                );
            }
        )*
    };
}

removals! {
    a_removed_device_is_the_platforms_to_word: Device, Device;
    a_never_admitted_device_is_worded_as_a_removed_one: NeverAdmitted, Device;
    a_removed_member_is_the_platforms_to_word: Member, Member;
}

#[test]
fn an_offline_device_is_the_platforms_to_word() {
    let cause = bae_sync_status::SyncCauseLine::Offline { unsent_changes: false };
    assert_eq!(
        BridgeSyncCause::from_core(cause),
        BridgeSyncCause::Offline { unsent_changes: false }
    );
}

#[test]
fn an_offline_device_with_unsent_changes_is_the_platforms_to_word() {
    let cause = bae_sync_status::SyncCauseLine::Offline { unsent_changes: true };
    assert_eq!(
        BridgeSyncCause::from_core(cause),
        BridgeSyncCause::Offline { unsent_changes: true }
    );
}

/// The causes that name the device reach a UI as themselves, not as a
/// catalog message, so each platform words them.
#[test]
fn device_causes_are_the_platforms_to_word() {
    use bae_sync_status::SyncCauseLine as C;
    assert_eq!(
        BridgeSyncCause::from_core(C::AwaitingFreshCopy),
        BridgeSyncCause::AwaitingFreshCopy
    );
    assert_eq!(BridgeSyncCause::from_core(C::ClockWrong), BridgeSyncCause::ClockWrong);
    assert_eq!(
        BridgeSyncCause::from_core(C::NoAccess(At::Cloud(coven::CloudProvider::Dropbox))),
        BridgeSyncCause::NoAccess { provider: bae_bridge_shared::BridgeCloudProvider::Dropbox }
    );
    assert_eq!(BridgeSyncCause::from_core(C::DeviceDiskFull), BridgeSyncCause::DeviceDiskFull);
    assert_eq!(
        BridgeSyncCause::from_core(C::DeviceKeysUnreadable),
        BridgeSyncCause::DeviceKeysUnreadable
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::BaeProblemOnDevice),
        BridgeSyncCause::BaeProblemOnDevice
    );
    assert_eq!(BridgeSyncCause::from_core(C::DeviceReplaced), BridgeSyncCause::DeviceReplaced);
    assert_eq!(
        BridgeSyncCause::from_core(C::EnterNewRestoreCode { device: None }),
        BridgeSyncCause::EnterNewRestoreCode { made_on: None }
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::EnterNewRestoreCode { device: Some("iPhone".into()) }),
        BridgeSyncCause::EnterNewRestoreCode {
            made_on: Some(BridgeMessage {
                key: "core.sync.cause.new_code_made_on".into(),
                args: vec![BridgeMessageArg::new("device", "iPhone".into())],
            })
        }
    );
    assert_eq!(
        BridgeSyncCause::from_core(C::SignedOut(coven::CloudProvider::Dropbox)),
        BridgeSyncCause::SignedOut { provider: bae_bridge_shared::BridgeCloudProvider::Dropbox }
    );
}
