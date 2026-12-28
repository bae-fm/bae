//! The `feed_*` calls: streams of values core sends many times a second, built
//! in [`crate::screens`], and the run of the feed that writes each as the
//! library's work, until the host cancels or drops the stream or the library
//! closes.

use std::sync::Arc;

use crate::screens::ImportFastValueStream;
use crate::BridgeImport;
use bae_bridge_shared::fast_value_stream::Writes;

impl BridgeImport {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(bae_app_base::CancellationToken, Writes<bae_app_base::OpenLibrary>) + '_ {
        |stop, writes| self.services.deliver_until(stop, writes)
    }
}

#[uniffi::export]
impl BridgeImport {
    /// Write how far through its step each running import is into a stream
    /// by candidate key.
    pub fn feed_import_percents(&self) -> Arc<ImportFastValueStream> {
        crate::screens::import_percents(self.runtime.clone(), self.run_feed())
    }

    /// Write how many folders each watched root's scan has read, of those it
    /// listed, into a stream by the folder's path, with their sum under `""`.
    pub fn feed_folder_scan_counts(&self) -> Arc<ImportFastValueStream> {
        crate::screens::folder_scan_counts(self.runtime.clone(), self.run_feed())
    }
}
