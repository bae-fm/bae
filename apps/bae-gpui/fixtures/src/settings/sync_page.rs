//! Libraries whose Sync page shots draw and whose tests open.

use std::time::Duration;

use bae_gpui_bae_kit::{
    bridge_reset_words, BridgeCloudHome, BridgeCloudProvider, BridgeCountdown,
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeFolderLabel, BridgeMemberAccess,
    BridgeMessage, BridgeMessageArg, BridgeRecordedStorage, BridgeRestoreCodeShare,
    BridgeStorageLocation, BridgeStoredAt, BridgeSyncCause, BridgeSyncFix, BridgeSyncResetCause,
    BridgeSyncShown, BridgeSyncStatusSnapshot, BridgeSyncTone, BridgeUndoneStorageSetup,
};
use bae_gpui_fake_core::{fake_now, sync_shown, with_storage, FakeBridgeHost, FakeLibrary};

use super::kept_library;
use crate::welcome_screen::kept_on;

/// The restore code that the design system draws.
pub fn drawn_restore_code() -> BridgeRestoreCodeShare {
    const CODE: &str = "CVR1-\
        UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XTPLPFT7V4SEH2KVJ72C\
        EUVW75EFR6EDT4SYWB5WKH7DNSIPZZ7FK4ZRI3R2WYOJFLJOOA7LQSAJ2XUID5ZZ\
        ZZG6ZDMEN4KHVDGAJGXBENYJQWX6HH7566TFJGVQ6KBNXJBTFQXKWOVOMPZOM7WB\
        BR6QMW4WXFOGO6MVN6A6WFHYM6L3VFZ5ZFKKIBJ5J6WJIBAGI3MNB";
    // The prefix is its own group, and the rest run in fours.
    let (prefix, rest) = CODE.split_at(5);
    let mut groups = vec![prefix.trim_end_matches('-').to_owned()];
    groups
        .extend(rest.as_bytes().chunks(4).map(|group| String::from_utf8_lossy(group).into_owned()));
    let last = groups.len() - 1;
    let masked_groups = groups
        .iter()
        .enumerate()
        .map(
            |(index, group)| {
                if index < 2 || index == last {
                    group.clone()
                } else {
                    "••••".to_owned()
                }
            },
        )
        .collect();
    BridgeRestoreCodeShare { code: groups.join(" "), masked_groups, qr_text: CODE.into() }
}

/// "Home music" stored in `location` with `access`, showing `shown`.
fn stored(
    location: Option<BridgeStorageLocation>,
    access: Option<BridgeMemberAccess>,
    shown: BridgeSyncShown,
) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.library.name = Some("Home music".into());
    library.seed = Ok(with_storage(BridgeRecordedStorage { location, access }));
    library.sync_shown = shown;
    FakeBridgeHost::with_library(library)
}

fn synced_shown() -> BridgeSyncShown {
    sync_shown("core.sync.synced", BridgeSyncTone::Success)
}

pub fn s3_location() -> BridgeStorageLocation {
    BridgeStorageLocation::S3 {
        bucket: "my-bucket".into(),
        region: "us-east-1".into(),
        endpoint: Some("https://s3.home.lan".into()),
        profile: None,
    }
}

fn s3_key() -> BridgeMemberAccess {
    BridgeMemberAccess::S3AccessKey { access_key_id: "a1b2c3d4e5f6".into() }
}

pub fn dropbox_location() -> BridgeStorageLocation {
    BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "music".into() },
        account_label: Some("name@example.com".into()),
        folder_label: Some(BridgeFolderLabel {
            name: "Music".into(),
            web_url: "https://www.dropbox.com/home/Music".into(),
        }),
    }
}

/// A library synced to S3 with this computer's access key.
pub fn s3() -> FakeBridgeHost {
    stored(Some(s3_location()), Some(s3_key()), synced_shown())
}

/// A library synced to a shared Dropbox folder.
pub fn dropbox() -> FakeBridgeHost {
    stored(Some(dropbox_location()), None, synced_shown())
}

pub fn onedrive_location() -> BridgeStorageLocation {
    BridgeStorageLocation::OneDrive {
        drive_id: "drive".into(),
        folder_id: "albums".into(),
        account_label: Some("name@example.com".into()),
        folder_label: Some(BridgeFolderLabel {
            name: "Albums".into(),
            web_url: "https://onedrive.live.com/Albums".into(),
        }),
    }
}

/// A library synced to a shared OneDrive folder.
pub fn onedrive() -> FakeBridgeHost {
    let location = onedrive_location();
    stored(Some(location), None, synced_shown())
}

/// A library that Dropbox asked to slow down, which resumes in 42 seconds.
pub fn pending() -> FakeBridgeHost {
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::Message {
            message: BridgeMessage {
                key: "core.sync.cause.provider_wait".into(),
                args: vec![BridgeMessageArg::new("provider", "Dropbox".into())],
            },
            countdown: Some(BridgeCountdown {
                key: "core.sync.cause.provider_wait.countdown".into(),
                until: fake_now() + Duration::from_secs(42),
            }),
        }),
        last_synced: Some(fake_now() - Duration::from_secs(2 * 60 * 60)),
        ..sync_shown("core.sync.status.waiting_to_sync", BridgeSyncTone::Warning)
    };
    stored(Some(dropbox_location()), None, shown)
}

/// The state of a sign-out, which last synced three days ago.
fn signed_out(
    status_key: &str,
    provider: BridgeCloudProvider,
    fix: BridgeSyncFix,
) -> BridgeSyncShown {
    BridgeSyncShown {
        cause: Some(BridgeSyncCause::SignedOut { provider }),
        fix: Some(fix),
        last_synced: Some(fake_now() - Duration::from_secs(3 * 24 * 60 * 60)),
        short_status: BridgeMessage::plain("core.sync.status.signed_out"),
        ..sync_shown(status_key, BridgeSyncTone::Warning)
    }
}

/// A library whose Dropbox sign-in is gone.
pub fn signed_out_dropbox() -> FakeBridgeHost {
    let fix = BridgeSyncFix::SignIn { provider: BridgeCloudProvider::Dropbox };
    let shown =
        signed_out("core.sync.status.signed_out_dropbox", BridgeCloudProvider::Dropbox, fix);
    stored(Some(dropbox_location()), None, shown)
}

/// A library whose S3 storage refuses this computer's access key.
pub fn signed_out_s3() -> FakeBridgeHost {
    let shown = signed_out(
        "core.sync.status.signed_out_s3",
        BridgeCloudProvider::S3,
        BridgeSyncFix::EnterAccessKey,
    );
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library in which another copy of bae replaced this computer.
pub fn replaced() -> FakeBridgeHost {
    let cause = BridgeSyncResetCause::Replaced;
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::DeviceReplaced),
        fix: Some(reset_device(cause, BridgeStoredAt::Cloud)),
        ..sync_shown("core.sync.status.device_needs_reset", BridgeSyncTone::Danger)
    };
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library stored at `from`, whose data there is damaged, which stopped sync.
pub fn damaged_data(from: BridgeStoredAt) -> FakeBridgeHost {
    let fix = reset_device(BridgeSyncResetCause::DataDamaged, from.clone());
    let shown = BridgeSyncShown {
        fix: Some(fix),
        ..sync_shown("core.sync.status.device_needs_reset", BridgeSyncTone::Danger)
    };
    stored_at(&from, shown)
}

/// A library stored at `from`, whose sync is `shown`.
fn stored_at(from: &BridgeStoredAt, shown: BridgeSyncShown) -> FakeBridgeHost {
    let Some(computer) = kept_on(from) else {
        return stored(Some(s3_location()), Some(s3_key()), shown);
    };
    let mut library = kept_library::library(computer.as_deref());
    library.sync_shown = shown;
    FakeBridgeHost::with_library(library)
}

/// The fix that loads the library on this computer again from `from`.
fn reset_device(cause: BridgeSyncResetCause, from: BridgeStoredAt) -> BridgeSyncFix {
    let words = bridge_reset_words(from.clone()).offer;
    BridgeSyncFix::ResetDevice { cause, from, words }
}

/// A library stored at `from`, whose new restore code another device made.
pub fn new_restore_code(from: BridgeStoredAt) -> FakeBridgeHost {
    let shown = BridgeSyncShown {
        fix: Some(BridgeSyncFix::EnterRestoreCode { warning: from.restore_warning() }),
        ..sync_shown("core.sync.status.new_restore_code", BridgeSyncTone::Warning)
    };
    stored_at(&from, shown)
}

/// A library that another device's newer bae stopped.
pub fn newer_library() -> FakeBridgeHost {
    let cause = BridgeSyncCause::Message {
        message: BridgeMessage { key: "core.sync.cause.update_bae".into(), args: Vec::new() },
        countdown: None,
    };
    let shown = BridgeSyncShown {
        cause: Some(cause),
        fix: Some(BridgeSyncFix::CheckForUpdates),
        ..sync_shown("core.sync.status.update_needed", BridgeSyncTone::Warning)
    };
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library that could not reach its storage, which the person can try again.
pub fn offline() -> FakeBridgeHost {
    let shown = BridgeSyncShown {
        fix: Some(BridgeSyncFix::RetryNow),
        ..sync_shown("core.sync.offline", BridgeSyncTone::Neutral)
    };
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// What sync says of a library that just got its cloud home.
pub fn syncing() -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: sync_shown("core.sync.syncing", BridgeSyncTone::Neutral),
        setup_running: false,
        cloud_home: BridgeCloudHome::Recorded { location: dropbox_location() },
        undone_setup: None,
    }
}

/// What sync says once setting up the cloud home of a library on this computer alone was
/// undone.
pub fn undone_setup() -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: sync_shown("core.sync.status.not_synced", BridgeSyncTone::Neutral),
        setup_running: false,
        cloud_home: BridgeCloudHome::Absent,
        undone_setup: Some(BridgeUndoneStorageSetup {
            operation: 1,
            error: BridgeError::diagnostic(
                BridgeErrorCategory::StorageSetupUndone,
                "the setup was stopped partway",
            ),
        }),
    }
}
