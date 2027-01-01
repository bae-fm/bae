//! What a join that lost the computer goes on with.

use super::*;

fn not_reached() -> coven::BootstrapError {
    let error = coven::StorageError::from(coven::StorageFailure::ComputerNotReached);
    coven::BootstrapError::Sync(coven::SyncError::Storage(error))
}

#[test]
fn a_join_that_lost_the_computer_waits_for_it() {
    assert!(unanswered(&not_reached()));
}

/// The library of a join that coven has published is on this device, so the
/// join ends with coven's answer and makes no further call.
#[tokio::test]
async fn a_published_join_is_over() {
    let folder = bae_util::test_files::TestFolder::new();
    let (_, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        crate::SCHEMA,
        folder.path(),
        &bae_store::TestSources::system(),
        |builder| builder,
    )
    .await;
    let clock: coven::ClockRef = std::sync::Arc::new(coven::SystemClock);
    let published = coven::BootstrapError::Published {
        handle: handle.clone(),
        source: Box::new(not_reached()),
    };
    let ended = until_answered(
        Err(Box::new(published)),
        &Told::to(|status| panic!("a join that is over says nothing: {status:?}")),
        || async { panic!("a join that is over calls coven again") },
        coven::CloudProvider::OwnComputer,
        &clock,
        &LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &JoinControl::new(),
    )
    .await;
    let Err(error) = ended else { panic!("the published join's failure stands") };
    assert!(matches!(*error, coven::BootstrapError::Published { .. }));
    drop(error);
    handle.close().await.unwrap();
}
