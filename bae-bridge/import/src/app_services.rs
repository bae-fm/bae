//! The import area's calls on the open library.

mod import;
mod import_list_reads;
#[cfg(test)]
mod pane_tests;
mod selection;

use std::sync::Arc;

use bae_bridge_shared::fast_value_stream::{
    deliver_until, ProgressStream, ProgressWriter, StreamPulls, Writes,
};
use bae_bridge_shared::OperationRuntime;

use crate::types::BridgeImportFastValue;

pub use selection::{SelectedCandidate, SelectedRows, SelectionActionFailure};

/// The calls Mac import makes on the open library.
#[derive(Clone)]
pub struct ImportServices {
    library: bae_app_base::OpenLibrary,
    /// Where the next bulk action over the import list's selection reports
    /// how far it has got: the stream
    /// [`Self::selection_action_progress`] last handed out.
    selection_progress: Arc<ProgressStream<BridgeImportFastValue>>,
}

impl ImportServices {
    /// The calls on `library`, whose progress streams are pulled on
    /// `runtime`.
    pub fn new(library: bae_app_base::OpenLibrary, runtime: OperationRuntime) -> Self {
        Self { library, selection_progress: Arc::new(ProgressStream::new(runtime)) }
    }

    /// A new stream of how far a bulk action has got, which the actions
    /// started from now on write.
    pub(crate) fn selection_action_progress(&self) -> StreamPulls<BridgeImportFastValue> {
        self.selection_progress.feed()
    }

    /// Where one bulk action writes how far it has got.
    pub(crate) fn selection_action_writer(&self) -> ProgressWriter<BridgeImportFastValue> {
        self.selection_progress.writer()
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

    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen; see [`bae_bridge_shared::lists::reads::open_list_view`].
    pub(crate) fn open_list_view(
        &self,
        reads: crate::lists::ListReads,
        visible: bae_bridge_shared::lists::view::BridgeRowsOnScreen,
    ) -> crate::lists::ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }
}
