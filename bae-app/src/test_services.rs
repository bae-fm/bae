//! The apps' library service over a test library, opened through the
//! composition root's own step, for the tests of this crate and the crates
//! above it.

use crate::AppServices;
use bae_library::test_libraries::TestLibrary;
use bae_library::ServicesStartError;

/// The apps' library service over `library`, opened with playback on a
/// device that plays nothing and no stored queue restored.
pub async fn start_services(library: &TestLibrary) -> Result<AppServices, ServicesStartError> {
    Ok(AppServices::new(bae_library::test_libraries::start_services(library).await?))
}

/// [`start_services`] with playback on `device`.
pub async fn start_services_on(
    library: &TestLibrary,
    device: Box<dyn bae_playback::AudioOutputDevice>,
) -> Result<AppServices, ServicesStartError> {
    Ok(AppServices::new(bae_library::test_libraries::start_services_on(library, device).await?))
}
