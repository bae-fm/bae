//! The `feed_*` call: a stream of values core sends many times a second, built
//! in [`crate::screens`], and the run of the feed that writes it as the
//! library's work, until the host cancels or drops the stream or the library
//! closes.

use std::sync::Arc;

use crate::screens::ImportFastValueStream;
use crate::{BridgeImport, ImportServices};
use bae_bridge_shared::fast_value_stream::Writes;

impl BridgeImport {
    /// Where a stream's feed runs: as the library's work, until the stream
    /// is cancelled or dropped or the library closes.
    fn run_feed(
        &self,
    ) -> impl FnOnce(bae_app_base::CancellationToken, Writes<ImportServices>) + '_ {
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
}
