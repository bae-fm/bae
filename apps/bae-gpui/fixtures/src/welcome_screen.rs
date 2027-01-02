//! The computers the welcome screen's scenes run on.

use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeBeforeRemoval, BridgeBootstrapState, BridgeBootstrapStatus, BridgeBootstrapStep,
    BridgeClosingProgress, BridgeClosingStep, BridgeCloudProvider, BridgeCodeInfo,
    BridgeCodeMetadata, BridgeCodeS3Key, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeFolderLabel, BridgeInviteInfo, BridgeLibraryStanding, BridgeLibraryState,
    BridgeLoadProgress, BridgeLoadStep, BridgeOpenError, BridgeReplacedBy, BridgeStandingState,
    BridgeStorageFailure, BridgeStorageLocation, BridgeStoredAt, BridgeSyncTone,
};
use bae_gpui_fake_core::{fake_now, sync_shown, FakeBridgeHost, FakeLibrary};

use crate::settings::kept_library::COMPUTER;

/// A restore code that carries its S3 key.
pub const RESTORE_CODE: &str = "CVR1-RESTORE";
/// A restore code as long as a code is, with no S3 key to type.
pub const LONG_RESTORE_CODE: &str = "CVR1-UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XT";
/// A restore code whose S3 key the person types.
pub const RESTORE_CODE_WITHOUT_KEY: &str = "CVR1-NOKEY";
pub const INVITE_CODE: &str = "CVI1-INVITE";
pub const PAIRING_CODE: &str = "CVP1-PAIRING";

fn error(category: BridgeErrorCategory) -> BridgeError {
    BridgeError::diagnostic(category, "The fixture fails it")
}

/// A library that syncs to Dropbox.
fn home_music() -> FakeLibrary {
    let mut library = FakeLibrary::new("home-music");
    library.library.name = Some("Home music".into());
    let storage = BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "1".into() },
        account_label: Some("mara.quill@example.com".into()),
        folder_label: Some(BridgeFolderLabel {
            name: "Music".into(),
            web_url: "https://www.dropbox.com/home/Music".into(),
        }),
    };
    library.library.state = BridgeLibraryState::Openable { storage: Some(storage) };
    library.standing = Ok(BridgeLibraryStanding {
        state: BridgeStandingState::Sync {
            shown: sync_shown("core.sync.synced", BridgeSyncTone::Success),
        },
        last_synced: Some(fake_now() - Duration::from_secs(7_200)),
    });
    library
}

/// [`home_music`], which the launch leaves closed with nothing to report, so that the welcome
/// lists it, and which opens after that.
fn home_music_left_closed() -> FakeLibrary {
    let library = home_music();
    *library.first_open.lock().unwrap() =
        Some(BridgeOpenError::Failed { error: BridgeError::Cancelled });
    library
}

/// [`home_music`], which fails to open with `error`.
fn home_music_failing(error: BridgeOpenError) -> FakeLibrary {
    let mut library = home_music();
    library.open = Err(error);
    library
}

fn odiles_records() -> FakeLibrary {
    let mut library = FakeLibrary::new("odiles-records");
    library.library.name = Some("Odile’s records".into());
    library
}

fn listed(first: FakeLibrary, rest: impl IntoIterator<Item = FakeLibrary>) -> FakeBridgeHost {
    let mut host = FakeBridgeHost::empty_device();
    host.libraries = std::iter::once(first).chain(rest).map(Arc::new).collect();
    codes(&host);
    host
}

/// The welcome over two libraries.
pub fn libraries() -> FakeBridgeHost {
    listed(home_music_left_closed(), [odiles_records()])
}

/// The two libraries, the first with changes this computer has not sent.
pub fn libraries_with_unsent_changes() -> FakeBridgeHost {
    let mut library = home_music_left_closed();
    library.standing = Ok(BridgeLibraryStanding {
        state: BridgeStandingState::UnsentChanges,
        last_synced: Some(fake_now() - Duration::from_secs(7_200)),
    });
    listed(library, [odiles_records()])
}

/// The two libraries and one whose settings cannot be read.
pub fn libraries_with_an_unreadable_one() -> FakeBridgeHost {
    let mut unreadable = FakeLibrary::new("6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14");
    unreadable.library.name = None;
    unreadable.library.state = BridgeLibraryState::NameUnreadable;
    listed(home_music_left_closed(), [odiles_records(), unreadable])
}

/// The two libraries and an unfinished join that cannot be read.
pub fn libraries_with_a_damaged_join() -> FakeBridgeHost {
    let host = libraries();
    host.bootstrap.damaged_join("3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81".into());
    host
}

/// The libraries while this computer removes the first, which takes until the removal is
/// answered.
pub fn removing() -> FakeBridgeHost {
    let mut library = home_music_left_closed();
    library.closing_steps = vec![BridgeClosingProgress {
        step: BridgeClosingStep::LeavingLibrary,
        key: "core.library.closing_step.leaving_library".into(),
        fraction: None,
    }];
    let host = listed(library, [odiles_records()]);
    host.line.hold("remove_closed_library");
    host
}

/// The libraries on a computer that cannot reach the cloud to remove one.
pub fn removal_that_fails() -> FakeBridgeHost {
    let host = libraries();
    host.removals.answer_removal(Err(error(BridgeErrorCategory::Network)));
    host
}

/// The libraries, the first of which holds changes this computer has not sent.
pub fn removal_with_unsent_changes() -> FakeBridgeHost {
    let host = libraries();
    let before = BridgeBeforeRemoval { holds_unsent: true, computer_away: None };
    host.removals.answer_before(Ok(before));
    host
}

/// The two libraries, the first of which this computer keeps.
pub fn libraries_with_one_kept_here() -> FakeBridgeHost {
    let mut library = home_music_left_closed();
    let storage = Some(BridgeStorageLocation::OwnComputer { computer: None });
    library.library.state = BridgeLibraryState::Openable { storage };
    library.library.kept_here = true;
    listed(library, [odiles_records()])
}

/// [`libraries_with_one_kept_here`], where the first does not open.
pub fn libraries_with_a_damaged_one_kept_here() -> FakeBridgeHost {
    let mut library = home_music_left_closed();
    let error = error(BridgeErrorCategory::DatabaseDamaged);
    library.library.state = BridgeLibraryState::Unreadable { error };
    library.library.kept_here = true;
    library.library.offers_open = false;
    listed(library, [odiles_records()])
}

/// The two libraries, the first of which Ana's Mac keeps.
pub fn libraries_with_one_kept_on_another_computer() -> FakeBridgeHost {
    let mut library = home_music_left_closed();
    let storage = Some(BridgeStorageLocation::OwnComputer { computer: Some(COMPUTER.into()) });
    library.library.state = BridgeLibraryState::Openable { storage };
    listed(library, [odiles_records()])
}

/// The libraries, the first of which is stored at `from` and failed to open with core's offer of
/// a reset.
pub fn resettable(from: BridgeStoredAt) -> FakeBridgeHost {
    let reset = BridgeOpenError::ResetOffered {
        from: from.clone(),
        error: Box::new(error(BridgeErrorCategory::Database)),
    };
    let mut library = home_music_failing(reset);
    if let Some(computer) = kept_on(&from) {
        let storage = Some(BridgeStorageLocation::OwnComputer { computer });
        library.library.state = BridgeLibraryState::Openable { storage };
    }
    listed(library, [odiles_records()])
}

/// The computer that keeps a library stored at `from`, `Some(None)` for this one; none for a
/// library in the cloud.
pub(crate) fn kept_on(from: &BridgeStoredAt) -> Option<Option<String>> {
    match from {
        BridgeStoredAt::Cloud => None,
        BridgeStoredAt::Computer { name } => Some(Some(name.clone())),
        BridgeStoredAt::ThisComputer => Some(None),
    }
}

/// A computer whose library has a reset from `from` that stopped partway, which answers `answer`
/// when the launch finishes it.
pub fn unfinished_reset(from: BridgeStoredAt, answer: BridgeError) -> FakeBridgeHost {
    let library = home_music_failing(BridgeOpenError::ResetUnfinished {
        from,
        error: Box::new(error(BridgeErrorCategory::ReplacementUnfinished {
            by: BridgeReplacedBy::Reset,
        })),
    });
    let host = listed(library, []);
    host.bootstrap.answer(Err(answer));
    host
}

/// The sign-in that Dropbox refused.
pub fn signed_out() -> BridgeError {
    error(BridgeErrorCategory::SignedOut { provider: BridgeCloudProvider::Dropbox })
}

/// Cloud storage that cannot be reached.
pub fn unreachable() -> BridgeError {
    error(BridgeErrorCategory::Network)
}

/// A computer that keeps the library and does not answer.
pub fn computer_not_reached() -> BridgeError {
    error(BridgeErrorCategory::Storage { failure: BridgeStorageFailure::ComputerNotReached })
}

/// A reset that ended without saying why.
pub fn cancelled() -> BridgeError {
    BridgeError::Cancelled
}

/// A computer with no library, which reads each of the codes above.
pub fn new_computer() -> FakeBridgeHost {
    let host = FakeBridgeHost::empty_device();
    codes(&host);
    host
}

/// What a code for the library says, with or without the S3 key.
fn metadata(key_in_code: bool) -> BridgeCodeMetadata {
    BridgeCodeMetadata {
        library_id: "library-1".into(),
        member_id: "member-1".into(),
        provider: BridgeCloudProvider::S3,
        location: Some(BridgeStorageLocation::S3 {
            bucket: "music-library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        oauth_access: None,
        s3_key: if key_in_code { BridgeCodeS3Key::Held } else { BridgeCodeS3Key::Typed },
    }
}

/// The invite that `INVITE_CODE` reads as.
pub fn invite() -> BridgeInviteInfo {
    BridgeInviteInfo {
        metadata: metadata(true),
        library_name: "Home music".into(),
        inviter: "Ana".into(),
    }
}

fn codes(host: &FakeBridgeHost) {
    let restore = |key_in_code| BridgeCodeInfo::Restore { metadata: metadata(key_in_code) };
    host.bootstrap.code(RESTORE_CODE.into(), Ok(restore(true)));
    host.bootstrap.code(LONG_RESTORE_CODE.into(), Ok(restore(true)));
    host.bootstrap.code(RESTORE_CODE_WITHOUT_KEY.into(), Ok(restore(false)));
    host.bootstrap.code(INVITE_CODE.into(), Ok(BridgeCodeInfo::Invite { invite: invite() }));
    let pairing = BridgeCodeInfo::Pairing { metadata: metadata(true) };
    host.bootstrap.code(PAIRING_CODE.into(), Ok(pairing));
    // Each setup says at once where it stands, as core's calls do once they run.
    let status = BridgeBootstrapStatus::Connecting;
    host.bootstrap.first_state(BridgeBootstrapState {
        status,
        cancellable: true,
        unanswered: false,
    });
}

/// Where a load from cloud storage stands, with `done` of 100 parts of the download.
pub fn downloading(done: u64) -> BridgeBootstrapStep {
    let step = BridgeLoadStep::StreamingLibrary;
    BridgeBootstrapStep::Loading {
        progress: BridgeLoadProgress {
            step,
            key: "core.library.load_step.streaming_library".into(),
            done,
            total: 100,
            fraction: Some(done as f64 / 100.),
        },
    }
}
