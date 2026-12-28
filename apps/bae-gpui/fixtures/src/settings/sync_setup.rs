//! The cloud home setup sheet over a library with no cloud home, whose providers list the folders
//! that its boards show.

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeStorageFailure, BridgeStorageFolder, BridgeStorageLocation, BridgeStorageSetupProgress,
    BridgeStorageSetupStep,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeSyncReplies};

use super::library::not_synced;

/// A library with no cloud home, whose providers sign in and list the boards' folders.
pub fn folders() -> FakeBridgeHost {
    over(|_| {})
}

/// [`folders`], with the replies that `script` changes.
pub fn over(script: impl FnOnce(&mut FakeSyncReplies)) -> FakeBridgeHost {
    let host = not_synced();
    let mut replies = host.libraries[0].sync_replies.lock().unwrap();
    replies.sign_in.set(BridgeCloudProvider::Dropbox, vec![Ok(())]);
    replies.sign_in.set(BridgeCloudProvider::OneDrive, vec![Ok(())]);
    let shared = ["Family", "Music", "Photos"].map(dropbox_folder).to_vec();
    replies.dropbox_folders.set((), vec![Ok(shared)]);
    let root = one_drive_folder("OneDrive");
    let music = one_drive_folder("Music");
    replies.onedrive_root.set((), vec![Ok(root.clone())]);
    replies.onedrive_folders.set(root.location, vec![Ok(vec![music.clone()])]);
    let albums = ["Live", "Albums", "Mixes"].map(one_drive_folder).to_vec();
    replies.onedrive_folders.set(music.location, vec![Ok(albums)]);
    script(&mut replies);
    drop(replies);
    host
}

/// [`folders`], where Dropbox already has a folder of the name `Music`, so it refuses to make
/// another.
pub fn music_name_taken() -> FakeBridgeHost {
    over(|replies| {
        let taken = refusal(BridgeStorageFailure::AlreadyExists);
        replies.make_dropbox_folder.set("Music".into(), vec![Err(taken)]);
    })
}

/// What a setup run reports of `step`.
pub fn progress(step: BridgeStorageSetupStep) -> BridgeStorageSetupProgress {
    let key = match step {
        BridgeStorageSetupStep::CheckingLocation => "checking_location",
        BridgeStorageSetupStep::DetectingSettings => "detecting_settings",
        BridgeStorageSetupStep::ReadingAccount => "reading_account",
        BridgeStorageSetupStep::Connecting => "connecting",
        BridgeStorageSetupStep::CreatingStore => "creating_store",
        _ => unreachable!("no board shows this step"),
    };
    BridgeStorageSetupProgress {
        step,
        key: format!("core.library.storage_setup_step.{key}"),
        done: 0,
        total: 1,
        fraction: None,
    }
}

/// The refusal that core answers a setup or a new folder with.
pub fn refusal(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}

pub fn dropbox_folder(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: name.into() },
            account_label: None,
            folder_label: None,
        },
    }
}

pub fn one_drive_folder(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::OneDrive {
            drive_id: "drive".into(),
            folder_id: name.into(),
            account_label: None,
            folder_label: None,
        },
    }
}
