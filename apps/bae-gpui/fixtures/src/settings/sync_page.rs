//! Libraries whose Sync page shots draw and whose tests open.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeCountdown, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeFolderLabel, BridgeMemberAccess, BridgeMessage, BridgeMessageArg, BridgeRecordedStorage,
    BridgeRestoreCodeShare, BridgeStorageLocation, BridgeSyncCause, BridgeSyncFix, BridgeSyncShown,
    BridgeSyncStatusSnapshot, BridgeSyncStatusWord, BridgeSyncTone, BridgeUndoneStorageSetup,
};
use bae_gpui_fake_core::{fake_now, sync_shown, with_storage, FakeBridgeHost, FakeLibrary};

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
    sync_shown(BridgeSyncStatusWord::Synced, BridgeSyncTone::Success)
}

fn s3_location() -> BridgeStorageLocation {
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
        ..sync_shown(BridgeSyncStatusWord::WaitingToSync, BridgeSyncTone::Warning)
    };
    stored(Some(dropbox_location()), None, shown)
}

/// The state of a sign-out, which last synced three days ago.
fn signed_out(
    status: BridgeSyncStatusWord,
    cause: Option<BridgeSyncCause>,
    fix: BridgeSyncFix,
) -> BridgeSyncShown {
    BridgeSyncShown {
        cause,
        fix: Some(fix),
        last_synced: Some(fake_now() - Duration::from_secs(3 * 24 * 60 * 60)),
        ..sync_shown(status, BridgeSyncTone::Warning)
    }
}

/// A library whose Dropbox sign-in is gone.
pub fn signed_out_dropbox() -> FakeBridgeHost {
    let fix = BridgeSyncFix::SignIn { provider: BridgeCloudProvider::Dropbox };
    let shown = signed_out(BridgeSyncStatusWord::SignedOutOfDropbox, None, fix);
    stored(Some(dropbox_location()), None, shown)
}

/// A library whose S3 storage refuses this computer's access key.
pub fn signed_out_s3() -> FakeBridgeHost {
    let cause = Some(BridgeSyncCause::ChangesStayOnDevice);
    let shown =
        signed_out(BridgeSyncStatusWord::SignedOutOfS3, cause, BridgeSyncFix::EnterAccessKey);
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library whose sync stopped at `status`, which `fix` corrects.
fn stopped(status: BridgeSyncStatusWord, fix: BridgeSyncFix) -> FakeBridgeHost {
    let shown = BridgeSyncShown { fix: Some(fix), ..sync_shown(status, BridgeSyncTone::Warning) };
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library in which another copy of bae replaced this computer.
pub fn replaced() -> FakeBridgeHost {
    stopped(BridgeSyncStatusWord::DeviceNeedsReset, BridgeSyncFix::ResetDevice)
}

/// A library whose new restore code another device made.
pub fn new_restore_code() -> FakeBridgeHost {
    stopped(BridgeSyncStatusWord::NewRestoreCode, BridgeSyncFix::EnterRestoreCode)
}

/// A library that could not reach its storage, which the person can try again.
pub fn offline() -> FakeBridgeHost {
    let shown = BridgeSyncShown {
        fix: Some(BridgeSyncFix::RetryNow),
        ..sync_shown(BridgeSyncStatusWord::Offline, BridgeSyncTone::Neutral)
    };
    stored(Some(s3_location()), Some(s3_key()), shown)
}

/// A library on this computer alone.
pub fn not_synced() -> FakeBridgeHost {
    stored(None, None, sync_shown(BridgeSyncStatusWord::NotSynced, BridgeSyncTone::Neutral))
}

/// What sync says of a library that just got its cloud home.
pub fn syncing() -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: sync_shown(BridgeSyncStatusWord::Syncing, BridgeSyncTone::Neutral),
        setup_running: false,
        has_cloud_home: true,
        undone_setup: None,
    }
}

/// What sync says once setting up the cloud home of [`not_synced`] was undone.
pub fn undone_setup() -> BridgeSyncStatusSnapshot {
    BridgeSyncStatusSnapshot {
        shown: sync_shown(BridgeSyncStatusWord::NotSynced, BridgeSyncTone::Neutral),
        setup_running: false,
        has_cloud_home: false,
        undone_setup: Some(BridgeUndoneStorageSetup {
            operation: 1,
            error: BridgeError::diagnostic(
                BridgeErrorCategory::StorageSetupUndone,
                "the setup was stopped partway",
            ),
        }),
    }
}
