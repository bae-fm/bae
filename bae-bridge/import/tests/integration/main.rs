//! bae-bridge-import's integration tests, built as one test binary: Mac
//! import's calls over an open library.
//!
//! Run one area with a filter on its module: `builds bazel test
//! //bae-bridge/import:test_integration --test_arg=test_import_pane::`.

mod test_first_selection;
mod test_import_live_query_reruns;
mod test_import_pane;
mod test_import_selection;
mod test_scan_cost;

/// An open library with the import calls over it: a test makes the calls
/// Mac import's own service adds on `services`, and calls the library's
/// parts for the rest.
pub(crate) struct TestImport {
    pub(crate) library: bae_app_base::OpenLibrary,
    pub(crate) services: bae_bridge_import::ImportServices,
}

impl std::ops::Deref for TestImport {
    type Target = bae_bridge_import::ImportServices;

    fn deref(&self) -> &Self::Target {
        &self.services
    }
}

/// The import calls over `library`, opened with playback on a device that
/// plays nothing and no stored queue restored.
pub(crate) async fn start_services(
    library: &bae_app_base::test_libraries::TestLibrary,
) -> Result<TestImport, bae_app_base::ServicesStartError> {
    let library = bae_app_base::test_libraries::start_services(library).await?;
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    let runtime = bae_bridge_shared::OperationRuntime::new(
        tokio::runtime::Handle::current(),
        bae_diagnostics::Diagnostics::noop(),
    );
    let services = bae_bridge_import::ImportServices::new(library.clone(), runtime);
    Ok(TestImport { library, services })
}
