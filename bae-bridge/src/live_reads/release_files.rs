//! The Storage sheet's live read of a release's files on [`AppServices`].

use super::LiveReleaseFiles;
use super::*;
use bae_bridge_shared::live_reads::follow_request;
use bae_bridge_shared::BridgeReleaseFilesSnapshot;

/// The files of the release the subscription is set to, in the order it
/// asks for, as they change: each value answers the request set last.
/// Another release or order is a new request on the same read.
pub fn subscribe_release_files(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> LiveReleaseFiles {
    let query = crate::reads::release_files::subscribe_release_files(store);
    follow_request(library, query, |request, files| BridgeReleaseFilesSnapshot {
        request: request.clone(),
        files,
    })
}
