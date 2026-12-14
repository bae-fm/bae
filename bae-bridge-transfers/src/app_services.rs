//! The transfers area's calls on the open library.

mod list_reads;
mod release_queue_reads;
#[cfg(desktop)]
mod storage_inspector_reads;
mod storage_reads;

use bae_bridge_shared::fast_value_stream::{deliver_until, Writes};

#[derive(Clone)]
pub struct TransfersServices {
    library: bae_app_base::OpenLibrary,
}

impl TransfersServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        Self { library }
    }

    /// Run a stream's feed, `writes`, as the library's work, until `stop` is
    /// cancelled or the library closes.
    pub(crate) fn deliver_until(
        &self,
        stop: bae_app_base::CancellationToken,
        writes: Writes<bae_app_base::OpenLibrary>,
    ) {
        let library = self.library.clone();
        let diagnostics = self.library.diagnostics().clone();
        deliver_until(&self.library, diagnostics, stop, async move { writes(&library).await });
    }
}
