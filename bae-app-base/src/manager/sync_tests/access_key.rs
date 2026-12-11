//! Using a new S3 key: what each way it ends comes to, and the key the
//! library records for this person.

use super::*;
use bae_diagnostics::UiErrorCategory;

/// The S3 key `members` says the library records for this person.
fn recorded_key(members: &bae_members::membership::Members) -> Option<&str> {
    match &members.members.iter().find(|member| member.is_self)?.access {
        Some(coven::MemberAccess::S3AccessKey { access_key_id }) => Some(access_key_id),
        _ => None,
    }
}

/// Wait for the member list to show `key` as the recorded key.
async fn recorded_key_becomes(
    members: &mut coven::LiveQuery<bae_members::membership::Members, bae_store::DbError>,
    key: &str,
) {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while recorded_key(&members.next_inline().await.expect("the store is open").unwrap())
            != Some(key)
        {}
    })
    .await
    .unwrap_or_else(|_| panic!("the library never recorded the key {key}"));
}

/// A cancel nobody sends.
fn uncancelled() -> (tokio::sync::watch::Sender<bool>, tokio::sync::watch::Receiver<bool>) {
    tokio::sync::watch::channel(false)
}

/// A new key storage takes is saved and names the key the library recorded
/// before, and the library records the new key.
#[tokio::test]
async fn a_new_key_is_saved_and_recorded() {
    let (test, _temp) = setup_test_manager().await;
    connect_test_cloud_uploading(&test).await;
    let mut members = test.library.membership().subscribe_members();
    recorded_key_becomes(&mut members, "test-key").await;

    let (_cancel, cancelled) = uncancelled();
    let outcome = test
        .library
        .sync_status()
        .use_access_key("new-key".into(), coven::SecretText::new("new-secret".into()), &cancelled)
        .await;

    assert_eq!(
        outcome,
        bae_sync_status::AccessKeyOutcome::Saved { replaced: Some("test-key".into()) }
    );
    recorded_key_becomes(&mut members, "new-key").await;
}

/// The key the library already records is saved again with no old key to
/// delete, as on a device after another of the person's devices replaced it.
#[tokio::test]
async fn the_recorded_key_is_saved_with_no_old_key() {
    let (test, _temp) = setup_test_manager().await;
    connect_test_cloud_uploading(&test).await;

    let (_cancel, cancelled) = uncancelled();
    let outcome = test
        .library
        .sync_status()
        .use_access_key("test-key".into(), coven::SecretText::new("test-secret".into()), &cancelled)
        .await;

    assert_eq!(outcome, bae_sync_status::AccessKeyOutcome::Saved { replaced: None });
}

/// A cancel before the check ends it as cancelled, and the library keeps
/// its key.
#[tokio::test]
async fn a_cancelled_check_changes_nothing() {
    let (test, _temp) = setup_test_manager().await;
    connect_test_cloud_uploading(&test).await;
    let (cancel, cancelled) = uncancelled();
    cancel.send_replace(true);

    let outcome = test
        .library
        .sync_status()
        .use_access_key("new-key".into(), coven::SecretText::new("new-secret".into()), &cancelled)
        .await;

    assert_eq!(outcome, bae_sync_status::AccessKeyOutcome::Cancelled);
    let members = test.library.membership().members().await.unwrap();
    assert_eq!(recorded_key(&members), Some("test-key"));
}

/// A check that can't reach storage fails in the network's line, and the
/// library keeps its key.
#[tokio::test]
async fn an_unreachable_storage_fails_the_key_in_its_line() {
    let (test, _temp) = setup_test_manager().await;
    connect_test_cloud_uploading(&test).await;
    test.storage.set_online(false);

    let (_cancel, cancelled) = uncancelled();
    let outcome = test
        .library
        .sync_status()
        .use_access_key("new-key".into(), coven::SecretText::new("new-secret".into()), &cancelled)
        .await;

    let bae_sync_status::AccessKeyOutcome::Failed(bae_diagnostics::UiError::Diagnostic {
        category,
        ..
    }) = outcome
    else {
        panic!("an unreachable storage fails the key: {outcome:?}");
    };
    assert_eq!(category, UiErrorCategory::Storage(coven::StorageFailure::Network));
    test.storage.set_online(true);
    let members = test.library.membership().members().await.unwrap();
    assert_eq!(recorded_key(&members), Some("test-key"));
}
