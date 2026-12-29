//! The wait that the household's tests join under, when a join never ends or
//! fails before its approval.

use crate::own_process::in_own_process;
use bae_app_base::test_libraries::Household;
use bae_util::test_channels::HANG_GUARD;
use std::future::{pending, ready};

/// A join and an approval that never end fail at the hang guard, and the wait
/// prints what the owner's sync was doing. Neither future reports anything
/// itself, so the words are the wait's own.
#[test]
fn a_join_that_never_ends_reports_the_owners_sync() {
    let name = "test_household::a_join_that_never_ends_reports_the_owners_sync";
    let printed = in_own_process(name, || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let household = Household::new().await;
            // A paused clock runs ahead to the guard once nothing else runs.
            tokio::time::pause();
            let waited = household.join_while_approving(pending::<Result<(), ()>>(), pending());
            let ran = bae_store::test_devices::catching(waited).await;
            assert!(ran.is_err(), "the guard ends the wait");
            tokio::time::resume();
            household.owner.close().await.unwrap();
        });
    });
    if let Some(printed) = printed {
        assert!(printed.contains("The sync of the owner: "), "{printed}");
        assert!(printed.contains("On the owner, "), "{printed}");
    }
}

/// A join that fails while its approval still waits fails the wait at once,
/// which prints the join's error and what the owner's sync was doing.
#[test]
fn a_join_that_fails_before_its_approval_reports_its_error_at_once() {
    let name = "test_household::a_join_that_fails_before_its_approval_reports_its_error_at_once";
    let printed = in_own_process(name, || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let household = Household::new().await;
            let joining = ready(Err::<(), _>("the storage refused the join"));
            let began = std::time::Instant::now();
            let waited = household.join_while_approving(joining, pending());
            let ran = bae_store::test_devices::catching(waited).await;
            assert!(ran.is_err(), "the join's error fails the wait");
            assert!(began.elapsed() < HANG_GUARD, "no guard ran out");
            household.owner.close().await.unwrap();
        });
    });
    if let Some(printed) = printed {
        assert!(printed.contains("the storage refused the join"), "{printed}");
        assert!(printed.contains("The sync of the owner: "), "{printed}");
        assert!(printed.contains("On the owner, "), "{printed}");
    }
}
