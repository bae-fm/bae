//! What the tests of more than one read share.

use bae_util::test_channels::HANG_GUARD;

/// The absolute path stored by a scan that reads no files from disk.
pub(super) fn watched() -> std::path::PathBuf {
    bae_import::watched_path::host_root("/watched")
}

/// The next value `query` delivers; the test fails with a message if none
/// comes within the guard.
pub(super) async fn next_of<T: Clone + PartialEq + Send + 'static>(
    query: &mut coven::LiveQuery<T, bae_store::DbError>,
    what: &str,
) -> T {
    tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .unwrap_or_else(|_| panic!("{what}: no value was delivered"))
        .expect("the query stays open")
        .expect("the query reads")
}
