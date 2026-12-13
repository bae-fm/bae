//! A release's files as the Storage sheet's file table pulls them.

use bae_bridge_shared::BridgeError;

pulled_read! {
    /// A release's files in the order the Storage sheet's file table sorts by.
    /// The subscription keeps one live query open while the sheet is on screen,
    /// and when the table's sort order changes, the app changes that query's
    /// request with `set_request`. The subscription returns no files until
    /// `set_request` names a release.
    ReleaseFilesSubscription:
        crate::live_reads::LiveReleaseFiles => bae_bridge_shared::BridgeReleaseFilesSnapshot,
    converted by std::convert::identity,
    built by release_files
}

#[uniffi::export]
impl ReleaseFilesSubscription {
    /// Read `request` from now on; `None` reads nothing.
    pub fn set_request(
        &self,
        request: Option<bae_bridge_shared::BridgeReleaseFilesRequest>,
    ) -> Result<(), BridgeError> {
        self.inner.set(request).map(|_revision| ()).map_err(BridgeError::from)
    }
}
