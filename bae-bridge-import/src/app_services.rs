//! The import area's calls on the open library.

mod import;
mod import_list_reads;
mod pane;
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
        writes: Writes<ImportServices>,
    ) {
        let services = self.clone();
        let diagnostics = self.library.diagnostics().clone();
        deliver_until(&self.library, diagnostics, stop, async move { writes(&services).await });
    }

    /// The id of a catalog apply that the app follows.
    pub(crate) fn new_catalog_apply(&self) -> bae_import::CatalogApplyId {
        self.library.import().new_catalog_apply()
    }

    /// The network read `apply` waits on, live.
    pub(crate) fn subscribe_catalog_apply_step(
        &self,
        apply: &bae_import::CatalogApplyId,
    ) -> bae_store::live_query::LiveValues<Option<bae_import::CatalogApplyStep>> {
        self.library.import().subscribe_catalog_apply_step(apply)
    }

    /// Close the library these calls go to, as the composition root closes
    /// it, for a test that holds only this service.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn close_for_test(&self) -> Result<(), bae_app_base::LibraryError> {
        self.library.close().await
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
