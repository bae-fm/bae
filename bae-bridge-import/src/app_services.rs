//! The import area's calls on the open library.

mod import;
mod import_list_reads;
#[cfg(test)]
mod pane_tests;
mod selection;

use bae_bridge_shared::fast_value_stream::{deliver_until, Writes};

pub use selection::SelectionActionFailure;

/// The calls Mac import makes on the open library.
#[derive(Clone)]
pub struct ImportServices {
    library: bae_app_base::OpenLibrary,
}

impl ImportServices {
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

    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen; see [`bae_bridge_shared::lists::reads::open_list_view`].
    pub(crate) fn open_list_view(
        &self,
        reads: crate::lists::ListReads,
        visible: bae_bridge_shared::lists::view::Visible,
    ) -> crate::lists::ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }
}
