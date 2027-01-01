use super::*;
use crate::sync_shown::SyncStatusWord;

/// How coven's sync state names a cause: the state it shows.
pub(crate) type Names = fn(coven::SyncCause) -> coven::SyncState;

/// The status from coven's sync state and the rows read beside it: coven's
/// answer to what a retry would do, and why the last start failed.
pub(crate) fn read(
    state: coven::SyncState,
    retry_effect: coven::RetryEffect,
    error: Option<UiError>,
) -> SyncStatusSnapshot {
    SyncStatusSnapshot {
        coven: coven::SyncStatus { state, last_synced: None },
        error,
        retry_effect,
        storage_setup: None,
        location: None,
        kept_by: None,
        barriers: Barriers::default(),
    }
}

/// coven's sync state and coven's answer to what a retry would do now.
pub(crate) fn snapshot(
    state: coven::SyncState,
    retry_effect: coven::RetryEffect,
) -> SyncStatusSnapshot {
    read(state, retry_effect, None)
}

/// coven's sync state, while sync runs.
pub(crate) fn alone(state: coven::SyncState) -> SyncStatusSnapshot {
    snapshot(state, coven::RetryEffect::Pass)
}

/// A pass moving, or a file moving.
pub(crate) fn moving() -> coven::SyncState {
    coven::SyncState::Syncing(coven::SyncActivity::Receiving)
}

/// No storage location recorded on this device.
pub(crate) fn disconnected() -> coven::SyncState {
    coven::SyncState::NotSynced
}

/// The state coven's sync state names `pass` by, as `named` says.
pub(crate) fn ended(pass: coven::LastPass, named: Names) -> coven::SyncState {
    named(coven::SyncCause::Pass(pass))
}

/// The last pass blocked at a slot for `reason`, with the error that
/// blocked it, named by the state `named`.
pub(crate) fn blocked(
    reason: coven::PendingReason,
    error: Option<&str>,
    named: Names,
) -> coven::SyncState {
    ended(
        coven::LastPass::Blocked {
            slot: coven::Slot::new(3).unwrap(),
            reason,
            error: error.map(str::to_string),
        },
        named,
    )
}

/// The text coven keeps for an S3 request that never reached the provider:
/// its class, and each layer of its cause.
const UNREACHABLE_S3: &str = "S3: Network: S3 request failed: dispatch failure: io error: \
     client error (Connect): invalid peer certificate: UnknownIssuer";

pub(crate) fn offline() -> coven::SyncState {
    ended(
        coven::LastPass::Offline {
            failure: coven::StorageFailure::Network,
            error: UNREACHABLE_S3.into(),
        },
        coven::SyncState::Offline,
    )
}

/// The last pass failed as a whole with `failure`, named by the state
/// `named`.
pub(crate) fn failed_status(failure: coven::StatusFailure, named: Names) -> coven::SyncState {
    ended(coven::LastPass::Failed { failure, error: "the pass failed".into() }, named)
}

#[test]
fn a_failed_pass_with_no_pending_records_does_not_claim_synced() {
    let status = alone(failed_status(
        coven::StatusFailure::Storage(coven::StorageFailure::PermissionDenied),
        coven::SyncState::NoAccess,
    ));
    assert_eq!(status.shown().status, SyncStatusWord::NoAccess { shared_copy: false });
    assert!(matches!(
        status.failure(),
        Some(UiError::Diagnostic {
            category: bae_diagnostics::UiErrorCategory::Storage(
                coven::StorageFailure::PermissionDenied
            ),
            ..
        })
    ));
}

/// Only coven's syncing state is syncing: a finished, waiting, offline,
/// blocked, failed, stopped or absent sync is not, however long its loop
/// runs.
#[test]
fn only_a_moving_pass_is_syncing() {
    let syncing = |state| alone(state).syncing();
    assert!(syncing(moving()));
    assert!(!syncing(synced()));
    assert!(!syncing(coven::SyncState::WaitingToSync(coven::SyncWait::NotSyncing)));
    assert!(!syncing(offline()));
    assert!(!syncing(blocked(
        coven::PendingReason::Removed(coven::Removal::Device),
        None,
        coven::SyncState::Failed,
    )));
    assert!(!syncing(failed_status(coven::StatusFailure::Other, coven::SyncState::Failed)));
    assert!(!snapshot(synced(), coven::RetryEffect::NotSyncing).syncing());
    assert!(!syncing(disconnected()));
}

/// While coven's sync state is syncing, the status shows no failure: the
/// state names none.
#[test]
fn a_moving_pass_shows_no_earlier_failure() {
    let status = alone(moving());
    assert_eq!(status.shown().status, SyncStatusWord::Syncing);
    assert_eq!(status.failure(), None);
}

pub(crate) fn record(reason: coven::PendingReason) -> coven::PendingRecord {
    coven::PendingRecord::new(coven::PendingSubject::Connection, reason)
}

fn category(snapshot: &SyncStatusSnapshot) -> bae_diagnostics::UiErrorCategory {
    let Some(UiError::Diagnostic { category, .. }) = snapshot.failure() else {
        panic!("the failed pass is the status's failure");
    };
    category
}

/// A removed device says it was removed, and nothing it offers would
/// register it again: its record is only reviewed, never reset.
#[test]
fn a_removed_device_says_so_and_offers_nothing_that_registers_it() {
    assert_eq!(category(&alone(removed_state())), bae_diagnostics::UiErrorCategory::DeviceRemoved);
}

/// A joined device whose admission the library refused was never in it, and
/// shows as a removed one: removed, with nothing to retry and its record
/// only reviewed (coven §13.2).
#[test]
fn a_device_whose_admission_was_refused_shows_as_removed() {
    assert_eq!(
        category(&alone(removed(coven::Removal::NeverAdmitted))),
        bae_diagnostics::UiErrorCategory::DeviceRemoved
    );
    let refused = SyncRetryOutcome::from(coven::RetryOutcome::Failed(coven::PassFailure::Failed {
        error: coven::SyncFailure::Removed(coven::Removal::NeverAdmitted),
    }));
    assert!(
        matches!(
            refused,
            SyncRetryOutcome::Failed(UiError::Diagnostic {
                category: bae_diagnostics::UiErrorCategory::DeviceRemoved,
                ..
            })
        ),
        "{refused:?}"
    );
}

/// Another copy of this device is the one sync failure a reset answers.
#[test]
fn another_copy_of_this_device_is_answered_by_a_reset() {
    assert_eq!(
        category(&alone(needs_reset_state())),
        bae_diagnostics::UiErrorCategory::DeviceResetRequired
    );
}

/// When a copy finds another installation using its device id, the status
/// asks for a reset too, and its failure line names that cause.
#[test]
fn a_copy_that_finds_its_id_in_use_says_so() {
    let state = coven::SyncState::NeedsReset {
        reason: coven::ResetReason::DeviceIdInUse,
        unsent: coven::UnsentWork { writes: 2, files: 1 },
    };
    let Some(UiError::Diagnostic { category, detail, .. }) = alone(state).failure() else {
        panic!("a state that needs a reset is a failure");
    };
    assert_eq!(category, bae_diagnostics::UiErrorCategory::DeviceResetRequired);
    assert!(detail.contains("another installation uses this device's id"), "{detail}");
}

/// Core resets right away only a copy that found its id in use, from where the
/// library is stored, with the unsent edits and files that the reset discards.
#[test]
fn only_a_copy_behind_another_installation_resets_at_once() {
    let unsent = coven::UnsentWork { writes: 2, files: 1 };
    let behind = coven::SyncState::NeedsReset { reason: coven::ResetReason::DeviceIdInUse, unsent };
    let located = |state| {
        let mut status = alone(state);
        status.location = Some(crate::test_fixtures::kept_location());
        status.kept_by = Some(super::KeptBy::ThisComputer);
        super::CopyBehind::of(&status).unwrap()
    };
    let from = crate::StoredAt::ThisComputer;
    assert_eq!(located(behind), Some(super::CopyBehind { from, unsent }));
    assert_eq!(located(needs_reset_state()), None);
    let keys_replaced = coven::SyncState::NeedsReset {
        reason: coven::ResetReason::MemberKeysReplaced {
            member: coven::MemberId(uuid::Uuid::from_u128(7)),
            by: None,
        },
        unsent,
    };
    assert_eq!(located(keys_replaced), None);
    assert_eq!(located(synced()), None);
}

/// A copy behind another installation with no storage recorded has nowhere to
/// reset from, which is an error and not a copy that needs no reset.
#[test]
fn a_copy_behind_with_no_storage_recorded_is_an_error() {
    let status = alone(coven::SyncState::NeedsReset {
        reason: coven::ResetReason::DeviceIdInUse,
        unsent: coven::UnsentWork { writes: 2, files: 1 },
    });
    let behind = super::CopyBehind::of(&status);
    assert!(matches!(behind, Err(super::CopyBehindError::NoStorage)), "{behind:?}");
}

/// An S3 request that never reached the provider, as coven reports it to
/// the retry that waited on it: its class, and a cause whose message names
/// each layer below it.
fn unreachable_s3() -> std::sync::Arc<coven::StorageError> {
    std::sync::Arc::new(coven::StorageError::Provider {
        provider: coven::CloudProvider::S3,
        failure: coven::StorageFailure::Network,
        source: Box::new(std::io::Error::other(
            "S3 request failed: dispatch failure: io error: client error (Connect): \
             invalid peer certificate: UnknownIssuer",
        )),
    })
}

fn connection_record(failure: coven::StorageFailure) -> coven::PendingRecord {
    record(coven::PendingReason::Storage {
        provider: coven::CloudProvider::S3,
        answered: failure != coven::StorageFailure::Network,
        failure,
    })
}

/// A retry that didn't sync answers with what the status shows for the
/// same failure: an offline pass is the network's, every layer of its
/// cause kept, and a removed device says so.
#[test]
fn a_failed_retry_answers_with_the_failure_the_status_shows() {
    use bae_diagnostics::UiErrorCategory as C;
    let offline =
        SyncRetryOutcome::from(coven::RetryOutcome::Failed(coven::PassFailure::Offline {
            error: unreachable_s3(),
        }));
    assert!(
        matches!(&offline, SyncRetryOutcome::Failed(UiError::Diagnostic {
            category: C::Network,
            detail,
            ..
        }) if detail == UNREACHABLE_S3),
        "{offline:?}"
    );
    let removed = SyncRetryOutcome::from(coven::RetryOutcome::Failed(coven::PassFailure::Failed {
        error: coven::SyncFailure::Removed(coven::Removal::Device),
    }));
    assert!(
        matches!(
            removed,
            SyncRetryOutcome::Failed(UiError::Diagnostic { category: C::DeviceRemoved, .. })
        ),
        "{removed:?}"
    );
}

/// A slot blocked since before this process opened has no error of its
/// own; the retry's answer still says why, from the slot's reason.
#[test]
fn a_retry_held_by_a_slot_blocked_before_opening_names_its_reason() {
    let blocked =
        SyncRetryOutcome::from(coven::RetryOutcome::Failed(coven::PassFailure::Blocked {
            slot: coven::Slot::new(7).unwrap(),
            reason: coven::PendingReason::Removed(coven::Removal::Device),
            error: None,
        }));
    assert!(
        matches!(&blocked, SyncRetryOutcome::Failed(UiError::Diagnostic { detail, .. })
            if detail.contains("Slot(7)") && detail.contains("Removed")),
        "{blocked:?}"
    );
}

/// What coven refuses as damaged.
fn damaged() -> coven::PendingReason {
    coven::PendingReason::Refused(coven::Refusal::ContentHash)
}

/// Asserts that the retry coven answers with `failure` says the device needs
/// a reset, as the status line does.
fn assert_retry_says_reset(failure: coven::PassFailure) {
    let answer = SyncRetryOutcome::from(coven::RetryOutcome::Failed(failure));
    assert!(
        matches!(
            answer,
            SyncRetryOutcome::Failed(UiError::Diagnostic {
                category: bae_diagnostics::UiErrorCategory::DeviceResetRequired,
                ..
            })
        ),
        "{answer:?}"
    );
}

#[test]
fn a_retry_held_by_a_damaged_slot_says_the_device_needs_a_reset() {
    assert_retry_says_reset(coven::PassFailure::Blocked {
        slot: coven::Slot::new(7).unwrap(),
        reason: damaged(),
        error: None,
    });
}

#[test]
fn a_retry_held_by_coven_work_on_damaged_data_says_the_device_needs_a_reset() {
    assert_retry_says_reset(coven::PassFailure::Failed {
        error: coven::SyncFailure::Operation(Box::new(record(damaged()))),
    });
}

#[test]
fn a_failed_operation_on_damaged_data_shows_as_needing_a_reset() {
    let operation = coven::StatusFailure::Operation(record(damaged()));
    let listed = alone(failed_status(operation, coven::SyncState::Failed));
    assert_eq!(category(&listed), bae_diagnostics::UiErrorCategory::DeviceResetRequired);
}

/// A cleanup takes the category of what it waits on, as the status line takes
/// its words.
#[test]
fn a_cleanup_waiting_on_damaged_data_shows_as_needing_a_reset() {
    let cleanup = coven::PendingReason::Cleanup {
        operation: Box::new(coven::PendingReason::Failed(coven::LocalFailure::DiskOther)),
        cleanup: Box::new(damaged()),
    };
    let operation = coven::StatusFailure::Operation(record(cleanup));
    let listed = alone(failed_status(operation, coven::SyncState::Failed));
    assert_eq!(category(&listed), bae_diagnostics::UiErrorCategory::DeviceResetRequired);
}

/// The provider's cooldown keeps its end, and sync not running says so.
#[test]
fn a_retry_that_could_not_run_says_why() {
    let until = std::time::UNIX_EPOCH + std::time::Duration::from_secs(600);
    assert!(matches!(
        SyncRetryOutcome::from(coven::RetryOutcome::CoolingDown { until }),
        SyncRetryOutcome::CoolingDown { until: at } if at == until
    ));
    assert!(matches!(
        SyncRetryOutcome::from(coven::RetryOutcome::NotSyncing),
        SyncRetryOutcome::NotSyncing
    ));
    assert!(matches!(
        SyncRetryOutcome::from(coven::RetryOutcome::Synced { finished_at: until }),
        SyncRetryOutcome::Synced
    ));
}

#[test]
fn an_offline_status_names_every_layer_of_its_cause() {
    assert_eq!(
        alone(offline()).failure(),
        Some(UiError::diagnostic(bae_diagnostics::UiErrorCategory::Network, UNREACHABLE_S3))
    );
}

/// A failure is logged once, with its whole cause, when it appears or
/// changes; the same failure read again, or a change to anything else,
/// logs nothing more.
#[test]
fn a_new_sync_failure_is_logged_once() {
    let syncing = alone(moving());
    let failed = alone(offline());
    let logged = failed.failure_to_log(Some(&syncing)).expect("the new failure is logged");
    let UiError::Diagnostic { category, detail, .. } = &logged;
    assert_eq!(*category, bae_diagnostics::UiErrorCategory::Network);
    assert_eq!(detail, UNREACHABLE_S3);
    assert_eq!(failed.failure_to_log(Some(&failed)), None);
    assert_eq!(syncing.failure_to_log(Some(&failed)), None);
    assert!(failed.failure_to_log(None).is_some());
}

/// A blocked slot that names coven's sync state surfaces the error that
/// blocked it, in the class of its reason; a device that opened already
/// blocked has no error, and shows its reason in that class instead.
#[test]
fn a_blocked_slot_surfaces_the_error_that_blocked_it() {
    let blocked = |error: Option<&str>| {
        alone(blocked(
            coven::PendingReason::Storage {
                provider: coven::CloudProvider::S3,
                failure: coven::StorageFailure::QuotaExceeded,
                answered: true,
            },
            error,
            coven::SyncState::StorageFull,
        ))
    };
    assert_eq!(
        blocked(Some(UNREACHABLE_S3)).failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::QuotaExceeded),
            UNREACHABLE_S3
        ))
    );
    let Some(UiError::Diagnostic { category, .. }) = blocked(None).failure() else {
        panic!("a slot blocked since before the library opened shows its reason");
    };
    assert_eq!(
        category,
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::QuotaExceeded)
    );
}

/// A removed device shows the removal as its failure.
#[test]
fn a_removed_device_shows_its_removal_as_its_failure() {
    let status = alone(removed_state());
    assert_eq!(
        status.failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::DeviceRemoved,
            removal_text(coven::Removal::Device),
        ))
    );
    assert_eq!(status.shown().status, SyncStatusWord::RemovedFromTheLibrary);
}

/// A device its storage signed out names the provider as the problem, with
/// the pass's error as the detail, whatever class the pass's failure had.
#[test]
fn a_signed_out_device_shows_the_provider_as_its_failure() {
    let provider = coven::CloudProvider::Dropbox;
    let state = ended(
        coven::LastPass::Failed {
            failure: coven::StatusFailure::Storage(coven::StorageFailure::Authentication),
            error: "the provider refused the sign-in".into(),
        },
        |cause| coven::SyncState::SignedOut {
            provider: coven::CloudProvider::Dropbox,
            cause: Some(cause),
        },
    );
    assert_eq!(
        alone(state).failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::SignedOut(provider),
            "the provider refused the sign-in",
        ))
    );
}

/// A state a pending record names shows the error coven keeps beside the
/// record, and bae doesn't log it again: coven logged it as it recorded it.
#[test]
fn a_state_a_record_names_shows_its_records_error() {
    let mut record = connection_record(coven::StorageFailure::Network);
    record.cause = Some(UNREACHABLE_S3.into());
    let status = alone(coven::SyncState::Offline(coven::SyncCause::Pending(record)));
    assert_eq!(
        status.failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::storage_category(coven::StorageFailure::Network),
            UNREACHABLE_S3,
        ))
    );
    assert_eq!(status.failure_to_log(Some(&alone(moving()))), None);
}

/// coven logs why it couldn't load or rebuild a part of the library, so it
/// isn't logged again, though the status shows it in its reason's category.
#[test]
fn an_audience_that_a_pass_kept_back_is_not_logged_again() {
    let record = coven::PendingRecord::new(
        coven::PendingSubject::Audience(coven::Audience::Store),
        coven::PendingReason::Refused(coven::Refusal::ContentHash),
    );
    let failed = alone(ended(
        coven::LastPass::Failed {
            failure: coven::StatusFailure::Audience(record),
            error: "the snapshot's content does not match its hash".into(),
        },
        coven::SyncState::Failed,
    ));
    assert_eq!(failed.failure_to_log(Some(&alone(moving()))), None);
    assert_eq!(
        failed.failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::DeviceResetRequired,
            "the snapshot's content does not match its hash",
        ))
    );
}

/// coven logs the error that blocked a slot itself, so it isn't logged
/// again, though the status shows it.
#[test]
fn a_blocked_slot_is_not_logged_again() {
    let blocked = alone(blocked(
        coven::PendingReason::Removed(coven::Removal::Device),
        Some(UNREACHABLE_S3),
        coven::SyncState::Failed,
    ));
    assert_eq!(blocked.failure_to_log(Some(&alone(moving()))), None);
    assert!(blocked.failure().is_some());
}

/// A device an admin removed, with nothing left unsent.
pub(crate) fn removed_state() -> coven::SyncState {
    removed(coven::Removal::Device)
}

/// A device that isn't in the library for `removal`, with nothing left
/// unsent.
pub(crate) fn removed(removal: coven::Removal) -> coven::SyncState {
    coven::SyncState::Removed { removal, unsent: coven::UnsentWork { writes: 0, files: 0 } }
}

/// An installation another one replaced, with nothing left unsent.
pub(crate) fn needs_reset_state() -> coven::SyncState {
    coven::SyncState::NeedsReset {
        reason: coven::ResetReason::Replaced,
        unsent: coven::UnsentWork { writes: 0, files: 0 },
    }
}

pub(crate) fn synced() -> coven::SyncState {
    coven::SyncState::Synced
}

/// The text coven keeps for an S3 failure the provider answered.
const ANSWERED_S3: &str = "S3 answered HTTP 503";

/// A storage failure the provider answered with `ANSWERED_S3`.
fn answered(failure: coven::StorageFailure) -> coven::PendingReason {
    coven::PendingReason::Storage { provider: coven::CloudProvider::S3, failure, answered: true }
}

/// Sync in `state` shows a failure. Every state a failure names does,
/// whatever named it.
fn assert_shows_a_failure(state: coven::SyncState) {
    assert!(alone(state.clone()).failure().is_some(), "{state:?}");
}

/// A pass that failed shows as sync's failure.
#[test]
fn a_failed_pass_shows_a_failure() {
    assert_shows_a_failure(ended(
        coven::LastPass::Failed {
            failure: coven::StatusFailure::Storage(coven::StorageFailure::Protocol),
            error: ANSWERED_S3.into(),
        },
        coven::SyncState::Failed,
    ));
}

/// A pass that went offline shows as sync's failure.
#[test]
fn an_offline_pass_shows_a_failure() {
    assert_shows_a_failure(ended(
        coven::LastPass::Offline {
            failure: coven::StorageFailure::Network,
            error: "unreachable".into(),
        },
        coven::SyncState::Offline,
    ));
}

/// A blocked slot shows the error that blocked it as sync's failure.
#[test]
fn a_blocked_slot_with_its_error_shows_a_failure() {
    assert_shows_a_failure(blocked(
        answered(coven::StorageFailure::Protocol),
        Some(ANSWERED_S3),
        coven::SyncState::Failed,
    ));
}

/// A blocked slot with no error kept still shows a failure.
#[test]
fn a_blocked_slot_with_no_error_shows_a_failure() {
    assert_shows_a_failure(blocked(
        answered(coven::StorageFailure::Protocol),
        None,
        coven::SyncState::Failed,
    ));
}

/// coven's own failed operation shows as sync's failure.
#[test]
fn a_failed_operation_shows_a_failure() {
    let operation = coven::PendingRecord::new(
        coven::PendingSubject::Operation {
            id: coven::OperationId(5),
            kind: coven::OperationKind::Invite,
        },
        answered(coven::StorageFailure::Protocol),
    );
    assert_shows_a_failure(ended(
        coven::LastPass::Failed {
            failure: coven::StatusFailure::Operation(operation),
            error: "the invite failed".into(),
        },
        coven::SyncState::Failed,
    ));
}

/// A pending record that names the state shows as sync's failure.
#[test]
fn a_pending_record_shows_a_failure() {
    assert_shows_a_failure(coven::SyncState::NoAccess(coven::SyncCause::Pending(record(
        answered(coven::StorageFailure::PermissionDenied),
    ))));
}

/// Another copy of this device shows as sync's failure.
#[test]
fn a_replaced_copy_shows_a_failure() {
    assert_shows_a_failure(coven::SyncState::NeedsReset {
        reason: coven::ResetReason::Replaced,
        unsent: coven::UnsentWork { writes: 0, files: 0 },
    });
}

/// A pending record that names the state shows the error coven keeps beside
/// it, in the category of its reason.
#[test]
fn a_pending_records_failure_shows_its_error() {
    let mut pending = record(answered(coven::StorageFailure::Authentication));
    pending.cause = Some(ANSWERED_S3.into());
    let failed = alone(coven::SyncState::NoAccess(coven::SyncCause::Pending(pending)));
    assert_eq!(
        failed.failure(),
        Some(UiError::diagnostic(
            bae_diagnostics::storage_category(coven::StorageFailure::Authentication),
            ANSWERED_S3,
        ))
    );
}
