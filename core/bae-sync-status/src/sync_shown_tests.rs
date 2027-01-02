use crate::sync_shown::{
    StoredAt, SyncCauseLine, SyncFix, SyncResetCause, SyncShown, SyncStatusWord, SyncTone,
};
use crate::sync_status::tests::*;
use crate::sync_status::{StorageSetupState, SyncStatusSnapshot};
use bae_diagnostics::UiError;
use coven::CloudProvider as P;
use StoredAt as At;
use SyncCauseLine as C;
use SyncFix as F;

/// A moment sync last finished, for the tests of when it shows.
fn finished() -> std::time::SystemTime {
    std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000)
}

/// A folder label with a page to open.
fn folder_label() -> coven::FolderLabel {
    coven::FolderLabel {
        name: "Music".into(),
        web_url: url::Url::parse("https://example.com/folder").unwrap(),
    }
}

/// A location on `provider`, a Dropbox or OneDrive one with a folder label.
pub(crate) fn location_on(provider: coven::CloudProvider) -> coven::StorageConfig {
    match provider {
        coven::CloudProvider::S3 => coven::StorageConfig::S3 {
            bucket: "bucket".into(),
            region: "region".into(),
            endpoint: None,
            profile: None,
        },
        coven::CloudProvider::Dropbox => coven::StorageConfig::Dropbox {
            location: coven::DropboxLocation::SharedFolder { namespace_id: "1".into() },
            account_label: None,
            folder_label: Some(folder_label()),
        },
        coven::CloudProvider::OneDrive => coven::StorageConfig::OneDrive {
            drive_id: "drive".into(),
            folder_id: "folder".into(),
            account_label: None,
            folder_label: Some(folder_label()),
        },
        coven::CloudProvider::CloudKit => coven::StorageConfig::CloudKit {
            container: "container".into(),
            owner: "owner".into(),
            zone: "zone".into(),
        },
        coven::CloudProvider::OwnComputer => crate::test_fixtures::kept_location(),
        coven::CloudProvider::StorageService => coven::StorageConfig::StorageService {
            address: coven::ServiceAddress::new("https://storage.example.com").unwrap(),
        },
    }
}

/// The top block for `state` in a library on `provider`, sync having last
/// finished at [`finished`], with no failed start.
fn shown_on(provider: coven::CloudProvider, state: coven::SyncState) -> SyncShown {
    shown_on_location(location_on(provider), state)
}

/// The top block for `state` in a library at `location`, as [`shown_on`].
fn shown_on_location(location: coven::StorageConfig, state: coven::SyncState) -> SyncShown {
    SyncStatusSnapshot {
        coven: coven::SyncStatus { state, last_synced: Some(finished()) },
        error: None,
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(location),
        kept_by: None,
        barriers: crate::Barriers::default(),
    }
    .shown()
}

/// A state coven names by the pending record `record`.
fn named_by(record: coven::PendingRecord, named: Names) -> coven::SyncState {
    named(coven::SyncCause::Pending(record))
}

/// Each state shows its words, its color, its cause and its fix, as the
/// Sync page's boards draw them.
#[test]
fn every_state_shows_its_words_color_cause_and_fix() {
    use SyncTone as T;
    let dropbox = |state| shown_on(P::Dropbox, state);
    let check = |shown: SyncShown, status, tone, cause: Option<SyncCauseLine>, fix| {
        assert_eq!((shown.status, shown.tone, shown.cause, shown.fix), (status, tone, cause, fix));
    };

    check(dropbox(disconnected()), W::NotSynced, T::Neutral, None, None);
    check(dropbox(moving()), W::Syncing, T::Neutral, None, None);
    check(dropbox(synced()), W::Synced, T::Success, None, None);
    let waits = |wait| dropbox(coven::SyncState::WaitingToSync(wait));
    check(waits(coven::SyncWait::NotSyncing), W::WaitingToSync, T::Neutral, None, None);
    let key_copy = coven::SyncWait::KeyCopy {
        audience: coven::Audience::Store,
        key: coven::KeyId(uuid::Uuid::from_u128(1)),
        holders: Vec::new(),
    };
    check(waits(key_copy), W::WaitingToSync, T::Warning, None, None);
    let snapshot = coven::SyncWait::Snapshot { audience: coven::Audience::Store };
    check(waits(snapshot), W::WaitingToSync, T::Warning, Some(C::AwaitingFreshCopy), None);
    check(
        waits(coven::SyncWait::Retrying { at: finished() }),
        W::WaitingToSync,
        T::Warning,
        Some(C::Retrying { stored_at: At::Cloud(P::Dropbox), at: finished() }),
        Some(F::RetryNow),
    );
    check(
        waits(coven::SyncWait::CoolingDown { until: finished() }),
        W::WaitingToSync,
        T::Warning,
        Some(C::ProviderWait { stored_at: At::Cloud(P::Dropbox), until: finished() }),
        None,
    );
    let waiting = Some(C::Offline { unsent_changes: false });
    check(dropbox(offline()), W::Offline, T::Warning, waiting, None);
    let unsent = ended(
        coven::LastPass::Offline { failure: coven::StorageFailure::Network, error: "".into() },
        coven::SyncState::OfflineWithUnsentChanges,
    );
    let kept = Some(C::Offline { unsent_changes: true });
    check(dropbox(unsent), W::OfflineWithUnsentChanges, T::Warning, kept, None);

    let update = failed_status(
        coven::StatusFailure::UpdateRequired(coven::RequiredUpdate::AppSchema { version: 9 }),
        coven::SyncState::UpdateNeeded,
    );
    check(
        dropbox(update),
        W::UpdateNeeded,
        T::Warning,
        Some(C::UpdateBae),
        Some(F::CheckForUpdates),
    );
    let signed_out =
        |provider| shown_on(provider, coven::SyncState::SignedOut { provider, cause: None });
    check(
        signed_out(P::Dropbox),
        W::SignedOut(P::Dropbox),
        T::Warning,
        Some(C::SignedOut(P::Dropbox)),
        Some(F::SignIn(P::Dropbox)),
    );
    check(
        signed_out(P::OneDrive),
        W::SignedOut(P::OneDrive),
        T::Warning,
        Some(C::SignedOut(P::OneDrive)),
        Some(F::SignIn(P::OneDrive)),
    );
    check(
        signed_out(P::S3),
        W::SignedOut(P::S3),
        T::Warning,
        Some(C::SignedOut(P::S3)),
        Some(F::EnterAccessKey),
    );
    // With no cause this device holds no sign-in for the location, so bae
    // sets it up again. With one, iCloud refuses the account, which signs in
    // from the system's settings.
    check(
        signed_out(P::CloudKit),
        W::SignedOut(P::CloudKit),
        T::Warning,
        Some(C::SignedOut(P::CloudKit)),
        Some(F::SignIn(P::CloudKit)),
    );
    let refused = failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::Authentication),
        |cause| coven::SyncState::SignedOut {
            provider: coven::CloudProvider::CloudKit,
            cause: Some(cause),
        },
    );
    check(
        shown_on(P::CloudKit, refused),
        W::SignedOut(P::CloudKit),
        T::Warning,
        Some(C::ICloudAccountRefused),
        Some(F::OpenSystemSettings),
    );

    let by_pass = |failure, named: Names| dropbox(failed_status(failure, named));
    let replaced = Some(F::ResetDevice(SyncResetCause::Replaced, At::Cloud(P::Dropbox)));
    check(
        dropbox(needs_reset_state()),
        W::DeviceNeedsReset,
        T::Danger,
        Some(C::DeviceReplaced),
        replaced.clone(),
    );
    let id_in_use = coven::SyncState::NeedsReset {
        reason: coven::ResetReason::DeviceIdInUse,
        unsent: coven::UnsentWork { writes: 0, files: 0 },
    };
    check(dropbox(id_in_use), W::DeviceNeedsReset, T::Danger, Some(C::DeviceReplaced), replaced);
    let member = coven::MemberId(uuid::Uuid::from_u128(7));
    let replaced_by = |by: Option<coven::ReplacingDevice>| {
        dropbox(coven::SyncState::NeedsReset {
            reason: coven::ResetReason::MemberKeysReplaced { member, by },
            unsent: coven::UnsentWork { writes: 1, files: 0 },
        })
    };
    let device = |owner| coven::ReplacingDevice {
        device: coven::NamedDevice { id: coven::DeviceId(3), name: "iPhone".into() },
        member: owner,
    };
    // The member's own device made the code, so the cause names it; an
    // admin's device, or none read, names nothing.
    for (by, named) in [
        (Some(device(member)), Some("iPhone".to_owned())),
        (Some(device(coven::MemberId(uuid::Uuid::from_u128(8)))), None),
        (None, None),
    ] {
        check(
            replaced_by(by),
            W::NewRestoreCode,
            T::Warning,
            Some(C::EnterNewRestoreCode { device: named }),
            Some(F::EnterRestoreCode(At::Cloud(P::Dropbox))),
        );
    }
    check(
        by_pass(
            coven::StatusFailure::Storage(coven::StorageFailure::ClockSkew),
            coven::SyncState::ClockWrong,
        ),
        W::ClockWrong,
        T::Danger,
        Some(C::ClockWrong),
        Some(F::Reconnect),
    );
    // Dropbox's App folder has no folder label, so no page to open.
    let app_folder = |state| {
        shown_on_location(
            coven::StorageConfig::Dropbox {
                location: coven::DropboxLocation::AppFolder,
                account_label: None,
                folder_label: None,
            },
            state,
        )
    };
    check(
        app_folder(storage_full()),
        W::StorageFull(None),
        T::Danger,
        Some(C::StorageFull(At::Cloud(P::Dropbox))),
        Some(F::RetryNow),
    );
}

/// Lost access, as coven reports it.
fn access_refused() -> coven::SyncState {
    failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::PermissionDenied),
        coven::SyncState::NoAccess,
    )
}

/// A missing folder, as coven reports it.
fn folder_gone() -> coven::SyncState {
    failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::ContainerNotFound),
        coven::SyncState::FolderMissing,
    )
}

/// Full cloud storage, as coven reports it.
fn storage_full() -> coven::SyncState {
    failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::QuotaExceeded),
        coven::SyncState::StorageFull,
    )
}

/// A limit that the storage service reached, as coven reports it.
fn limit_reached(limit: coven::StorageLimit) -> coven::SyncState {
    let full = coven::StorageFull { limit, amount: 9, used: 8 };
    failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::StorageFull(full)),
        coven::SyncState::StorageFull,
    )
}

/// Each case is a problem of a library on one provider, shown in the danger
/// color with its words, cause and fix.
macro_rules! problems {
    ($($name:ident: $provider:ident, $state:expr, $status:expr, $cause:expr, $fix:expr;)*) => {
        $(
            #[test]
            fn $name() {
                let shown = shown_on(coven::CloudProvider::$provider, $state);
                assert_eq!(
                    (shown.status, shown.tone, shown.cause, shown.fix),
                    ($status, SyncTone::Danger, Some($cause), Some($fix)),
                );
            }
        )*
    };
}

use coven::Removal as R;
use coven::StorageLimit as Limit;
use SyncStatusWord as W;

problems! {
    lost_access_on_dropbox: Dropbox, access_refused(), W::NoAccess { shared_copy: false }, C::NoAccess(At::Cloud(P::Dropbox)), F::Reconnect;
    lost_access_on_one_drive: OneDrive, access_refused(), W::NoAccess { shared_copy: false }, C::NoAccess(At::Cloud(P::OneDrive)), F::Reconnect;
    lost_access_on_icloud: CloudKit, access_refused(), W::NoAccess { shared_copy: false }, C::NoAccess(At::Cloud(P::CloudKit)), F::Reconnect;
    lost_access_on_s3: S3, access_refused(), W::NoAccess { shared_copy: false }, C::NoAccess(At::Cloud(P::S3)), F::Reconnect;
    lost_access_on_bae_cloud: StorageService, access_refused(), W::NoAccess { shared_copy: false }, C::NoAccess(At::Cloud(P::StorageService)), F::Reconnect;
    missing_folder_on_dropbox: Dropbox, folder_gone(), W::FolderMissing { shared_copy: false }, C::FolderMissing(At::Cloud(P::Dropbox)), F::Reconnect;
    missing_folder_on_one_drive: OneDrive, folder_gone(), W::FolderMissing { shared_copy: false }, C::FolderMissing(At::Cloud(P::OneDrive)), F::Reconnect;
    missing_folder_on_icloud: CloudKit, folder_gone(), W::FolderMissing { shared_copy: false }, C::FolderMissing(At::Cloud(P::CloudKit)), F::Reconnect;
    missing_folder_on_s3: S3, folder_gone(), W::FolderMissing { shared_copy: false }, C::FolderMissing(At::Cloud(P::S3)), F::Reconnect;
    missing_library_on_bae_cloud: StorageService, folder_gone(), W::FolderMissing { shared_copy: false }, C::FolderMissing(At::Cloud(P::StorageService)), F::Reconnect;
    removed_device: Dropbox, removed(R::Device), W::RemovedFromTheLibrary, C::Removed(R::Device), F::RemoveFromThisDevice;
    removed_member: Dropbox, removed(R::Member), W::RemovedFromTheLibrary, C::Removed(R::Member), F::RemoveFromThisDevice;
    never_admitted_device: Dropbox, removed(R::NeverAdmitted), W::RemovedFromTheLibrary, C::Removed(R::NeverAdmitted), F::RemoveFromThisDevice;
    full_storage_on_dropbox: Dropbox, storage_full(), W::StorageFull(None), C::StorageFull(At::Cloud(P::Dropbox)), F::OpenInBrowser(folder_label());
    full_storage_on_one_drive: OneDrive, storage_full(), W::StorageFull(None), C::StorageFull(At::Cloud(P::OneDrive)), F::OpenInBrowser(folder_label());
    full_storage_on_icloud: CloudKit, storage_full(), W::StorageFull(None), C::StorageFull(At::Cloud(P::CloudKit)), F::OpenSystemSettings;
    full_storage_on_s3: S3, storage_full(), W::StorageFull(None), C::StorageFull(At::Cloud(P::S3)), F::RetryNow;
    full_bound_files_on_bae_cloud: StorageService, limit_reached(Limit::BoundFiles), W::StorageFull(None), C::StorageFull(At::Cloud(P::StorageService)), F::RetryNow;
    full_sync_objects_on_bae_cloud: StorageService, limit_reached(Limit::SyncObjects), W::StorageFull(None), C::StorageFull(At::Cloud(P::StorageService)), F::RetryNow;
}

/// A full amount at bae cloud refuses new music alone. Sync goes on, so the
/// state is no danger.
#[test]
fn a_full_amount_on_bae_cloud_stops_new_music() {
    let shown = shown_on(P::StorageService, limit_reached(Limit::Amount));
    assert_eq!(
        (shown.status, shown.tone, shown.cause, shown.fix),
        (W::StorageFull(None), SyncTone::Warning, Some(C::BaeCloudFull), Some(F::RetryNow)),
    );
}

/// An amount that ended says so, since the library may have space.
#[test]
fn an_ended_amount_on_bae_cloud_stops_new_music() {
    let shown = shown_on(P::StorageService, limit_reached(Limit::Ended));
    assert_eq!(
        (shown.status, shown.tone, shown.cause, shown.fix),
        (W::UploadsStopped, SyncTone::Warning, Some(C::BaeCloudClosed), Some(F::RetryNow)),
    );
}

/// The fix of the failure `failure`, which coven names `named`, while a retry
/// has the effect `effect`.
fn fix_of_a_failure(
    failure: coven::StorageFailure,
    named: Names,
    effect: coven::RetryEffect,
) -> Option<SyncFix> {
    let state = failed_status(coven::StatusFailure::Storage(failure), named);
    read(state, effect, None).shown().fix
}

/// Sync failed offers Reconnect while sync holds the failure until the person
/// has fixed its cause, since a retry then runs no pass, and Retry now
/// otherwise.
#[test]
fn a_held_refusal_turns_retry_now_into_reconnect() {
    let fix = |effect| {
        fix_of_a_failure(coven::StorageFailure::Protocol, coven::SyncState::Failed, effect)
    };
    assert_eq!(fix(coven::RetryEffect::Failed), Some(SyncFix::Reconnect));
    assert_eq!(fix(coven::RetryEffect::Pass), Some(SyncFix::RetryNow));
}

/// Cloud full with no page or setting to open offers Reconnect while sync also
/// holds a failure until the person has fixed its cause, and Retry now
/// otherwise.
#[test]
fn a_held_failure_turns_retry_now_of_cloud_full_into_reconnect() {
    let fix = |effect| {
        fix_of_a_failure(
            coven::StorageFailure::QuotaExceeded,
            coven::SyncState::StorageFull,
            effect,
        )
    };
    assert_eq!(fix(coven::RetryEffect::Failed), Some(SyncFix::Reconnect));
    assert_eq!(fix(coven::RetryEffect::Pass), Some(SyncFix::RetryNow));
}

/// Sync failed always offers a button, and says why in the words of its
/// cause: a file that can't be uploaded is named, and a provider's error is
/// told as the provider told it.
#[test]
fn sync_failed_says_why_and_offers_retry_now() {
    use coven::CloudProvider as P;
    let failed_by = |provider, reason| {
        shown_on(
            provider,
            named_by(
                coven::PendingRecord::new(
                    coven::PendingSubject::Upload {
                        device: coven::DeviceId(1),
                        object: coven::ObjectId(uuid::Uuid::from_u128(5)),
                    },
                    reason,
                ),
                coven::SyncState::Failed,
            ),
        )
    };
    let cause = |reason| {
        let shown = failed_by(P::Dropbox, reason);
        assert_eq!(
            (shown.status, shown.tone, shown.fix),
            (SyncStatusWord::SyncFailed, SyncTone::Danger, Some(SyncFix::RetryNow))
        );
        shown.cause.expect("a failure says why")
    };
    assert_eq!(
        cause(coven::PendingReason::FileUnavailable(coven::FileMissingReason::Source(
            coven::FileSourceFailure::Missing
        ))),
        SyncCauseLine::BaeProblemOnDevice
    );
    assert_eq!(
        cause(coven::PendingReason::Original {
            path: "/music/a.flac".into(),
            failure: coven::FileSourceFailure::Missing,
        }),
        SyncCauseLine::FileMissingOrChanged
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::DiskFull)),
        SyncCauseLine::DeviceDiskFull
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::DiskDenied)),
        SyncCauseLine::DeviceDiskDenied
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::DiskOther)),
        SyncCauseLine::BaeProblemOnDevice
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::KeyCustody)),
        SyncCauseLine::DeviceKeysUnreadable
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::Database)),
        SyncCauseLine::BaeProblemOnDevice
    );
    assert_eq!(
        cause(coven::PendingReason::Failed(coven::LocalFailure::Bug)),
        SyncCauseLine::BaeProblemOnDevice
    );
    assert_eq!(
        cause(coven::PendingReason::Storage {
            provider: P::Dropbox,
            failure: coven::StorageFailure::Protocol,
            answered: true,
        }),
        SyncCauseLine::ProviderError { stored_at: At::Cloud(P::Dropbox), detail: None }
    );
}

/// A migration of bae's that can't run over the rows that devices wrote offers
/// an update, since no retry clears it.
#[test]
fn a_migration_that_cannot_run_offers_an_update() {
    let record = coven::PendingRecord::new(
        coven::PendingSubject::Audience(coven::Audience::Store),
        coven::PendingReason::RebuildFailed,
    );
    let shown = shown_on(
        coven::CloudProvider::Dropbox,
        coven::SyncState::Failed(coven::SyncCause::Pending(record)),
    );
    assert_eq!(
        (shown.status, shown.tone, shown.cause, shown.fix),
        (
            SyncStatusWord::SyncFailed,
            SyncTone::Danger,
            Some(SyncCauseLine::BaeProblemOnDevice),
            Some(SyncFix::CheckForUpdates),
        )
    );
}

/// A part of the library that a pass couldn't load because its data is damaged
/// needs a reset, as each other thing refused as damaged does.
#[test]
fn a_part_of_the_library_refused_as_damaged_needs_a_reset() {
    let record = coven::PendingRecord::new(
        coven::PendingSubject::Audience(coven::Audience::Store),
        damaged(),
    );
    assert_needs_reset_for_damage(failed_status(
        coven::StatusFailure::Audience(record),
        coven::SyncState::Failed,
    ));
}

/// A refused request that the pass reports is told with the provider's words.
#[test]
fn a_refused_request_is_told_with_the_providers_words() {
    let refused = failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::Refused),
        coven::SyncState::Failed,
    );
    assert_eq!(
        shown_on(coven::CloudProvider::Dropbox, refused).cause,
        Some(SyncCauseLine::ProviderError {
            stored_at: At::Cloud(P::Dropbox),
            detail: Some("the pass failed".into()),
        })
    );
}

/// Asserts that `state`, which names what coven refuses as damaged, shows that
/// the device needs a reset: the same bytes are refused on every retry.
fn assert_needs_reset_for_damage(state: coven::SyncState) {
    let shown = shown_on(coven::CloudProvider::Dropbox, state);
    assert_eq!(
        (shown.status, shown.tone, shown.cause, shown.fix),
        (
            SyncStatusWord::DeviceNeedsReset,
            SyncTone::Danger,
            Some(SyncCauseLine::DataDamaged(At::Cloud(P::Dropbox))),
            Some(SyncFix::ResetDevice(SyncResetCause::DataDamaged, At::Cloud(P::Dropbox))),
        )
    );
}

fn damaged() -> coven::PendingReason {
    coven::PendingReason::Refused(coven::Refusal::ContentHash)
}

/// A record of this device's upload that `reason` holds.
fn upload_held_by(reason: coven::PendingReason) -> coven::PendingRecord {
    coven::PendingRecord::new(
        coven::PendingSubject::Upload {
            device: coven::DeviceId(1),
            object: coven::ObjectId(uuid::Uuid::from_u128(5)),
        },
        reason,
    )
}

#[test]
fn a_pass_stopped_at_damaged_data_needs_a_reset() {
    assert_needs_reset_for_damage(blocked(damaged(), None, coven::SyncState::Failed));
}

#[test]
fn an_upload_refused_as_damaged_needs_a_reset() {
    assert_needs_reset_for_damage(named_by(upload_held_by(damaged()), coven::SyncState::Failed));
}

#[test]
fn a_cleanup_waiting_on_damaged_data_needs_a_reset() {
    let cleanup = coven::PendingReason::Cleanup {
        operation: Box::new(coven::PendingReason::Failed(coven::LocalFailure::DiskOther)),
        cleanup: Box::new(damaged()),
    };
    assert_needs_reset_for_damage(named_by(upload_held_by(cleanup), coven::SyncState::Failed));
}

/// When sync last finished shows under a problem state, amber or red, and
/// under no other: never under Synced.
#[test]
fn last_synced_shows_under_a_problem_state_only() {
    let at = |state| shown_on(coven::CloudProvider::Dropbox, state).last_synced;
    assert_eq!(at(offline()), Some(finished()));
    assert_eq!(
        at(coven::SyncState::SignedOut { provider: coven::CloudProvider::Dropbox, cause: None }),
        Some(finished())
    );
    assert_eq!(at(removed_state()), Some(finished()));
    let waits = |wait| at(coven::SyncState::WaitingToSync(wait));
    assert_eq!(waits(coven::SyncWait::CoolingDown { until: finished() }), Some(finished()));
    assert_eq!(waits(coven::SyncWait::Retrying { at: finished() }), Some(finished()));
    assert_eq!(
        waits(coven::SyncWait::Snapshot { audience: coven::Audience::Store }),
        Some(finished())
    );
    assert_eq!(at(synced()), None);
    assert_eq!(at(moving()), None);
    assert_eq!(at(disconnected()), None);
    assert_eq!(at(coven::SyncState::WaitingToSync(coven::SyncWait::NotSyncing)), None);
}

/// A start that failed with storage set up shows as a failure with the
/// start's error as its cause, and Reconnect, also beside a running loop.
/// With no storage set up, the failed start shows nowhere.
#[test]
fn a_failed_start_shows_why_and_offers_reconnect() {
    let error =
        UiError::diagnostic(bae_diagnostics::UiErrorCategory::Internal, "the store key is missing");
    let status = |effect| read(synced(), effect, Some(error.clone())).shown();
    let stopped = status(coven::RetryEffect::NotSyncing);
    assert_eq!(stopped.status, SyncStatusWord::SyncFailed);
    assert_eq!(stopped.tone, SyncTone::Danger);
    assert_eq!(stopped.cause, Some(SyncCauseLine::Failure(error.clone())));
    assert_eq!(stopped.fix, Some(SyncFix::Reconnect));
    assert_eq!(status(coven::RetryEffect::Pass).fix, Some(SyncFix::Reconnect));
    let unset = read(disconnected(), coven::RetryEffect::NotSyncing, Some(error.clone())).shown();
    assert_eq!((unset.status, unset.fix), (SyncStatusWord::NotSynced, None));
}

/// While a setup runs, the state names it in place of every state that is
/// no problem, and a problem still shows.
#[test]
fn a_running_setup_names_the_state_until_a_problem_does() {
    let setting_up = |state| {
        let mut status = alone(state);
        status.storage_setup = Some(StorageSetupState::Running);
        status.shown().status
    };
    let setup = SyncStatusWord::SettingUpStorage;
    assert_eq!(setting_up(disconnected()), setup);
    assert_eq!(setting_up(moving()), setup);
    assert_eq!(setting_up(synced()), setup);
    assert_eq!(setting_up(offline()), SyncStatusWord::Offline);
    assert_eq!(setting_up(removed_state()), SyncStatusWord::RemovedFromTheLibrary);
}
