use std::task::Poll;

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibrarySessionHandle, LibrarySettings, S3KeyCalls};
use bae_gpui_bae_kit_store::PulledSubscription;

use crate::fake_core_contract::{answer, change, command, host, open, poll};
use crate::{FakeSync, OwedAnswers};

#[test]
fn pause_sync() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "set_sync_paused",
        sync.subscribe_uploads_paused(),
        || sync.set_sync_paused(true),
        |paused, ()| assert!(paused),
    );
}

#[test]
fn save_s3_sync_config() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "save_sync_config",
        handle.settings().subscribe_recorded_storage(),
        || sync.save_sync_config(s3(), sync.new_storage_setup_run()),
        |storage, setup| assert_eq!(storage.location, Some(setup.location)),
    );
}

fn s3() -> BridgeSaveSyncConfig {
    BridgeSaveSyncConfig {
        bucket: "fixture-bucket".into(),
        region: "fixture-region".into(),
        endpoint: None,
        access_key: "public-id".into(),
        secret_key: "fixture-secret".into(),
        profile: None,
    }
}

#[test]
fn cancel_storage_setup() {
    let line = OwedAnswers::default();
    let sync = FakeSync::open(&line);
    let mut setup = Box::pin(sync.save_sync_config(s3(), sync.new_storage_setup_run()));
    assert!(poll(&mut setup).is_pending());
    assert_eq!(sync.cancel_storage_setup(), BridgeSetupCancellation::Undoing);
    assert!(line.hand_on_next());
    assert!(matches!(poll(&mut setup), Poll::Ready(Err(BridgeError::Cancelled))));
    assert_eq!(sync.cancel_storage_setup(), BridgeSetupCancellation::NoSetup);
}

#[test]
fn replacement_key() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "use_access_key",
        handle.settings().subscribe_recorded_storage(),
        || {
            sync.clone().use_access_key(
                "new-id".into(),
                "fixture-secret".into(),
                BridgeCancellation::new(),
            )
        },
        |storage, result| {
            assert!(matches!(result, BridgeAccessKeyOutcome::Saved { .. }));
            assert_eq!(
                storage.access,
                Some(BridgeMemberAccess::S3AccessKey { access_key_id: "new-id".into() })
            );
        },
    );
}

macro_rules! sync_command {
    ($name:ident $(, $arg:expr)*) => {
        #[test]
        fn $name() {
            let host = host();
            let handle = open(&host, "library-1");
    let sync = handle.sync();
            command(handle.answers(), stringify!($name), || sync.$name($($arg),*), drop);
        }
    }
}

sync_command!(retry_now);
sync_command!(retry_outbox);
sync_command!(reconnect_sync);
sync_command!(cancel_release_transition, "release-fixture".into());

fn onedrive() -> BridgeStorageLocation {
    BridgeStorageLocation::OneDrive {
        drive_id: "drive".into(),
        folder_id: "folder".into(),
        account_label: None,
        folder_label: None,
    }
}

#[test]
fn setup_oauth_storage() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "setup_oauth_storage",
        handle.settings().subscribe_recorded_storage(),
        || sync.setup_oauth_storage(onedrive(), sync.new_storage_setup_run()),
        |storage, result| {
            assert_eq!(result.location, onedrive());
            assert_eq!(storage.location, Some(result.location));
        },
    );
}

#[test]
fn sign_in_again() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    answer(handle.answers(), sync.setup_oauth_storage(onedrive(), sync.new_storage_setup_run()))
        .unwrap();
    command(
        handle.answers(),
        "sign_in_again",
        || sync.sign_in_again(sync.new_storage_setup_run()),
        |setup| assert_eq!(setup.location, onedrive()),
    );
}

#[test]
fn sign_in() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    sync.replies.lock().unwrap().sign_in.set(BridgeCloudProvider::OneDrive, vec![Ok(())]);
    command(handle.answers(), "sign_in", || sync.sign_in(BridgeCloudProvider::OneDrive), |()| {});
}

fn folder() -> BridgeStorageFolder {
    BridgeStorageFolder { name: "Fixture folder".into(), location: onedrive() }
}

macro_rules! folder_command {
    ($method:ident, $slot:ident, $key:expr, $reply:expr; $($arg:expr),*) => {
        #[test]
        fn $method() {
            let host = host();
            let handle = open(&host, "library-1");
            let sync = handle.sync();
            sync.replies.lock().unwrap().$slot.set($key, vec![Ok($reply)]);
            command(handle.answers(), stringify!($method), || sync.$method($($arg),*), drop);
        }
    }
}

folder_command!(dropbox_shared_folders, dropbox_folders, (), vec![folder()];);
folder_command!(onedrive_root, onedrive_root, (), folder(););
folder_command!(onedrive_folders, onedrive_folders, onedrive(), vec![folder()]; onedrive());
folder_command!(create_dropbox_shared_folder, make_dropbox_folder, "Fixture folder".into(), folder(); "Fixture folder".into());
folder_command!(create_onedrive_folder, make_onedrive_folder, (onedrive(), "Fixture folder".into()), folder(); onedrive(), "Fixture folder".into());

#[test]
fn dismiss_undone_storage_setup() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    let read = sync.sync_sources().status;
    let mut snapshot = answer(handle.answers(), read.clone().next()).unwrap();
    snapshot.undone_setup =
        Some(BridgeUndoneStorageSetup { operation: 11, error: BridgeError::Cancelled });
    sync.set_status(snapshot);
    // The fixture still owes the failed setup before the dismissal.
    change(
        handle.answers(),
        "dismiss_undone_storage_setup",
        read,
        || sync.dismiss_undone_storage_setup(11),
        |row, ()| assert!(row.undone_setup.is_none()),
    );
}

#[test]
fn trigger_sync() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    sync.trigger_sync();
    assert_eq!(host.line.calls().last().unwrap().name, "trigger_sync");
    assert!(host.line.snapshot().pending_calls.is_empty());
}
