//! What the tests of more than one read share.

use bae_import::tables::test_library::Library;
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

/// Four releases on Done: A, then C and B, each imported for the cloud with a
/// file whose upload waits in this device's queue, then D, written in that
/// order.
pub(super) async fn done_with_two_uploading() -> Library {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    let uploading = |name: &str, imported_at: &str| {
        lib.import_uploading(lib.candidate(name), name, imported_at, name, Vec::new())
    };
    lib.write(
        lib.scan("A")
            + lib.scan("C")
            + lib.scan("B")
            + lib.scan("D")
            + lib.imported("A", "2026-01-01T00:00:00Z")
            + uploading("C", "2026-01-02T00:00:00Z")
            + uploading("B", "2026-01-03T00:00:00Z")
            + lib.imported("D", "2026-01-04T00:00:00Z"),
    )
    .await;
    lib
}
