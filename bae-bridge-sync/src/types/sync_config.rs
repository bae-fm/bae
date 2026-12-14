//! The S3 store a person enters.

use bae_bridge_shared::{BridgeError, BridgeS3Profile};

/// Fields entered for an S3 store; provider credentials remain in coven custody.
#[derive(Clone, uniffi::Record)]
pub struct BridgeSaveSyncConfig {
    pub bucket: String,
    pub region: String,
    pub endpoint: Option<String>,
    pub access_key: String,
    pub secret_key: String,
    pub profile: Option<BridgeS3Profile>,
}

impl BridgeSaveSyncConfig {
    pub(crate) fn into_core(self) -> Result<bae_sync_status::S3ConfigData, BridgeError> {
        Ok(bae_sync_status::S3ConfigData {
            bucket: self.bucket,
            region: self.region,
            endpoint: self.endpoint,
            access_key: self.access_key,
            secret_key: self.secret_key,
            profile: self.profile.map(BridgeS3Profile::into_core),
        })
    }
}
