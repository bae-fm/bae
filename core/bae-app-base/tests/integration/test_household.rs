//! The wait that the household's tests join under, when a join never ends.

use crate::own_process::in_own_process;
use bae_app_base::test_libraries::Household;
use std::future::pending;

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
            let waited = household.join_while_approving(pending::<()>(), pending());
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
