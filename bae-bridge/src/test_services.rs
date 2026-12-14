//! The apps' library service over a test library, opened through the
//! composition root's own step, for the tests of this crate and the crates
//! above it.

use crate::AppServices;
use bae_app_base::test_libraries::TestLibrary;
use bae_app_base::ServicesStartError;
use bae_bridge_transfers::TransfersServices;

/// The apps' library service over `library`, opened with playback on a
/// device that plays nothing and no stored queue restored.
pub async fn start_services(library: &TestLibrary) -> Result<AppServices, ServicesStartError> {
    Ok(AppServices::new(bae_app_base::test_libraries::start_services(library).await?))
}

/// The transfers area's service over `library`, opened as
/// [`start_services`] opens the apps' library service.
pub async fn start_transfers_services(
    library: &TestLibrary,
) -> Result<TransfersServices, ServicesStartError> {
    Ok(TransfersServices::new(bae_app_base::test_libraries::start_services(library).await?))
}
