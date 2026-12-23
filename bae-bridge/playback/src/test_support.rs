//! The open libraries the playback tests run over, and the playback object
//! over one.

use std::future::Future;
use std::sync::Arc;

use bae_app_base::test_libraries::{SeededReleaseLibrary, SEEDED_RELEASE_ID};
use bae_app_base::OpenLibrary;
use bae_bridge_shared::{BridgeError, OperationRuntime};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

use crate::BridgePlayback;

/// An open library over a release of its own, with the release's track ids in
/// order and the folder it lives in. Its playback plays on a device with no
/// hardware behind it.
pub(crate) struct SeededLibrary {
    pub library: OpenLibrary,
    pub release_id: String,
    pub track_ids: Vec<String>,
    _folder: TestFolder,
}

/// An open library holding one release of `track_count` tracks, with nothing
/// playing. The tracks have no audio file.
pub(crate) async fn seeded_library(track_count: usize) -> SeededLibrary {
    let SeededReleaseLibrary { library, track_ids, folder } =
        bae_app_base::test_libraries::seeded_release_library(track_count).await;
    let library =
        bae_app_base::test_libraries::start_services(&library).await.expect("the services start");

    SeededLibrary { library, release_id: SEEDED_RELEASE_ID.to_string(), track_ids, _folder: folder }
}

/// The playback object over `library`, running on the test's runtime.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub(crate) fn playback(library: &OpenLibrary) -> Arc<BridgePlayback> {
    let diagnostics = bae_diagnostics::Diagnostics::noop();
    BridgePlayback::new(
        library.clone(),
        OperationRuntime::new(tokio::runtime::Handle::current(), diagnostics.clone())
            .with_changes(library.store().undelivered_changes()),
        diagnostics,
    )
}

/// Pull `next` until `wanted` takes a value, failing the test if none ever
/// does.
pub(crate) async fn pull_until<T, F>(next: impl Fn() -> F, wanted: impl Fn(&T) -> bool) -> T
where
    F: Future<Output = Result<T, BridgeError>>,
{
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = next().await.expect("the pull reads");
            if wanted(&value) {
                return value;
            }
        }
    })
    .await
    .expect("the values get there")
}
