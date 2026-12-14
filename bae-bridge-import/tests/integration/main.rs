//! bae-bridge-import's integration tests, built as one test binary: Mac
//! import's calls over an open library.
//!
//! Run one area with a filter on its module: `builds bazel test
//! //bae-bridge-import:test_integration --test_arg=test_import_pane::`.

mod test_first_selection;
mod test_import_live_query_reruns;
mod test_import_pane;
mod test_import_selection;
mod test_scan_cost;

/// The import calls over `library`, opened with playback on a device that
/// plays nothing and no stored queue restored.
pub(crate) async fn start_services(
    library: &bae_app_base::test_libraries::TestLibrary,
) -> Result<bae_bridge_import::ImportServices, bae_app_base::ServicesStartError> {
    Ok(bae_bridge_import::ImportServices::new(
        bae_app_base::test_libraries::start_services(library).await?,
    ))
}
