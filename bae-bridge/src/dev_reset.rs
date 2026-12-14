//! The profile a debug app's dev reset recreates its library from. Only debug
//! macOS builds carry it.

use bae_bridge_shared::{BridgeError, BridgeS3Profile};
use bae_bridge_sync::BridgeSaveSyncConfig;

/// A dev library's profile. Mirrors `bae_app_base::dev_reset::DevResetProfile`.
#[derive(uniffi::Record)]
pub struct BridgeDevResetProfile {
    pub library_name: String,
    pub creator_name: String,
    pub sync_config: BridgeSaveSyncConfig,
    pub discogs_token: String,
    pub identify_automatically: bool,
    pub import_when_identified: bool,
}

/// Read the dev profile at `path`, which must be mode 600.
#[uniffi::export]
pub fn read_dev_reset_profile(path: String) -> Result<BridgeDevResetProfile, BridgeError> {
    let bae_app_base::dev_reset::DevResetProfile {
        library_name,
        creator_name,
        s3,
        discogs_token,
        identify_automatically,
        import_when_identified,
    } = bae_app_base::dev_reset::DevResetProfile::read(std::path::Path::new(&path))
        .map_err(profile_error)?;
    Ok(BridgeDevResetProfile {
        library_name: library_name.into_string(),
        creator_name: creator_name.into_string(),
        sync_config: BridgeSaveSyncConfig {
            bucket: s3.bucket,
            region: s3.region,
            endpoint: s3.endpoint,
            access_key: s3.access_key,
            secret_key: s3.secret_key,
            profile: s3.profile.map(BridgeS3Profile::from_core),
        },
        discogs_token,
        identify_automatically,
        import_when_identified,
    })
}

/// Every profile failure is a configuration error.
fn profile_error(error: bae_app_base::dev_reset::DevResetProfileError) -> BridgeError {
    BridgeError::config(&error)
}

#[cfg(test)]
#[path = "dev_reset_tests.rs"]
mod tests;
