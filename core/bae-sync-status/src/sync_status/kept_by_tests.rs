//! What the Sync page says of a library that a computer keeps, on that
//! computer and on the others.

use super::*;
use crate::sync_shown::{StoredAt, SyncCauseLine, SyncFix, SyncShown, SyncStatusWord, SyncTone};
use crate::sync_status::{sync_status_on, tests::*, SyncStatusSnapshot};
use bae_store::test_fixtures::temp_db;
use SyncCauseLine as C;
use SyncFix as F;
use SyncStatusWord as W;
use SyncTone as T;

/// A moment sync last finished.
fn finished() -> std::time::SystemTime {
    std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000)
}

/// Another device of a library that Ana's Mac keeps.
fn elsewhere() -> Option<KeptBy> {
    let computer = KeepingComputer { name: "Ana's Mac".into(), route: coven::ComputerRoute::None };
    Some(KeptBy::Another(computer))
}

/// The status of a library kept as `kept_by` says, in `state`.
fn status(kept_by: Option<KeptBy>, state: coven::SyncState) -> SyncStatusSnapshot {
    let mut status = alone(state);
    status.coven.last_synced = Some(finished());
    status.location = Some(crate::test_fixtures::kept_location());
    status.kept_by = kept_by;
    status
}

fn words(shown: SyncShown) -> (W, T, Option<C>, Option<F>) {
    (shown.status, shown.tone, shown.cause, shown.fix)
}

/// The last pass got no answer from the computer, with `writes` unsent.
fn not_reached(writes: u64) -> coven::SyncState {
    coven::SyncState::ComputerNotReached {
        cause: coven::SyncCause::Pass(coven::LastPass::Offline {
            failure: coven::StorageFailure::ComputerNotReached,
            error: "no address answered".into(),
        }),
        unsent: coven::UnsentWork { writes, files: 0 },
    }
}

fn storage_failed(failure: coven::StorageFailure, named: Names) -> coven::SyncState {
    failed_status(coven::StatusFailure::Storage(failure), named)
}

/// A sleeping computer is ordinary: its state is no problem and no failure for
/// Needs attention, and it says since when the computer has not answered.
#[test]
fn a_computer_that_does_not_answer_is_waited_for() {
    for writes in [0, 3] {
        let status = status(elsewhere(), not_reached(writes));
        let shown = status.shown();
        assert_eq!(shown.last_synced, Some(finished()));
        assert_eq!(
            words(shown),
            (
                W::WaitingForComputer("Ana's Mac".into()),
                T::Neutral,
                Some(C::ComputerNotReached {
                    computer: "Ana's Mac".into(),
                    since: Some(finished()),
                    unsent_changes: writes > 0,
                }),
                Some(F::RetryNow),
            )
        );
        assert_eq!(status.failure(), None);
    }
}

/// A refused local network shows only while the computer does not answer: an
/// address over the internet may reach it.
#[test]
fn a_refused_local_network_shows_while_the_computer_does_not_answer() {
    let refused = |state| {
        let mut status = status(elsewhere(), state);
        status.barriers.local_network_refused = true;
        words(status.shown())
    };
    assert_eq!(
        refused(not_reached(0)),
        (
            W::LocalNetworkOff,
            T::Warning,
            Some(C::LocalNetworkOff { computer: "Ana's Mac".into() }),
            Some(F::TurnOnLocalNetwork),
        )
    );
    assert_eq!(refused(coven::SyncState::Synced).0, W::Synced);
}

/// A computer that no device can connect to says so, except where sync has a
/// problem of its own.
#[test]
fn an_unreachable_computer_says_so_where_sync_has_no_problem() {
    let unreachable = |state| {
        let mut status = status(Some(KeptBy::ThisComputer), state);
        status.barriers.unreachable = true;
        words(status.shown())
    };
    let not_reachable = (W::NotReachable, T::Warning, Some(C::NotReachable), None);
    assert_eq!(unreachable(coven::SyncState::Synced), not_reachable);
    assert_eq!(unreachable(moving()), not_reachable);
    let locked = coven::SyncState::Failed(coven::SyncCause::Pending(coven::PendingRecord::new(
        coven::PendingSubject::Connection,
        coven::PendingReason::Failed(coven::LocalFailure::KeyCustody),
    )));
    assert_eq!(unreachable(locked).0, W::SyncFailed);
}

/// Each problem of the shared copy, on the computer that has it and on the
/// others.
#[test]
fn a_problem_of_the_shared_copy_names_where_it_is() {
    use coven::StorageFailure as S;
    use coven::SyncState as State;
    let ana = || StoredAt::Computer("Ana's Mac".into());
    let here = |failure, named: Names| {
        words(status(Some(KeptBy::ThisComputer), storage_failed(failure, named)).shown())
    };
    let there =
        |failure, named: Names| words(status(elsewhere(), storage_failed(failure, named)).shown());
    let retry = Some(F::RetryNow);

    let gone = W::FolderMissing { shared_copy: true };
    assert_eq!(
        here(S::ContainerNotFound, State::FolderMissing),
        (gone.clone(), T::Danger, Some(C::FolderMissing(StoredAt::ThisComputer)), retry.clone())
    );
    assert_eq!(
        there(S::ContainerNotFound, State::FolderMissing),
        (gone, T::Danger, Some(C::FolderMissing(ana())), retry.clone())
    );
    let refused = W::NoAccess { shared_copy: true };
    assert_eq!(
        there(S::PermissionDenied, State::NoAccess),
        (refused, T::Danger, Some(C::NoAccess(ana())), retry.clone())
    );
    assert_eq!(
        there(S::QuotaExceeded, State::StorageFull),
        (
            W::StorageFull(Some("Ana's Mac".into())),
            T::Danger,
            Some(C::StorageFull(ana())),
            retry.clone()
        )
    );
    // The full computer's own disk is the problem there.
    assert_eq!(
        here(S::QuotaExceeded, State::StorageFull),
        (W::SyncFailed, T::Danger, Some(C::DeviceDiskFull), retry)
    );
}

/// The name of another computer comes with its address list. This computer is
/// the keeping one where coven has no way to another.
#[test]
fn a_location_says_which_computer_keeps_the_library() {
    let location = crate::test_fixtures::kept_location();
    assert_eq!(KeptBy::at(Some(&location), None).unwrap(), Some(KeptBy::ThisComputer));
    assert_eq!(KeptBy::at(Some(&location), Some(coven::ComputerRoute::None)).unwrap(), elsewhere());
    assert_eq!(KeptBy::at(None, None).unwrap(), None);
}

/// A reset loads the library from the cloud, from the shared copy on the
/// computer that keeps it, or from that computer on another device.
#[test]
fn a_location_says_where_a_reset_loads_the_library_from() {
    let kept = crate::test_fixtures::kept_location();
    assert_eq!(StoredAt::of(&kept, true).unwrap(), StoredAt::ThisComputer);
    assert_eq!(StoredAt::of(&kept, false).unwrap(), StoredAt::Computer("Ana's Mac".into()));
    let dropbox = coven::StorageConfig::Dropbox {
        location: coven::DropboxLocation::SharedFolder { namespace_id: "1".into() },
        account_label: None,
        folder_label: None,
    };
    let cloud = StoredAt::Cloud(coven::CloudProvider::Dropbox);
    assert_eq!(StoredAt::of(&dropbox, false).unwrap(), cloud);
}

/// The status reads each fact while it holds.
#[tokio::test]
async fn the_status_reads_what_keeps_devices_apart_while_it_holds() {
    let (db, _tmp) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let sync = crate::test_fixtures::test_sync_status(&db);
    let barriers = async || db.read(|sql| sync_status_on(&sql)).await.unwrap().barriers;
    assert_eq!(barriers().await, Barriers::default());
    sync.record_unreachable(true).await.unwrap();
    sync.record_local_network_refused(true).await.unwrap();
    assert_eq!(barriers().await, Barriers { unreachable: true, local_network_refused: true });
    sync.record_unreachable(false).await.unwrap();
    assert_eq!(barriers().await, Barriers { unreachable: false, local_network_refused: true });
}
