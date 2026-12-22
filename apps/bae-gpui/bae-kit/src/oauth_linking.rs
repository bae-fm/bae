use std::collections::BTreeMap;

use crate::{BridgeCloudProvider, BridgeError};

#[derive(Clone, Default, PartialEq, Eq)]
pub struct OAuthLinking {
    pub dropbox_app_key: Option<String>,
    pub onedrive_client_id: Option<String>,
}

impl OAuthLinking {
    pub fn parse(bytes: &[u8]) -> Result<Self, BridgeError> {
        let mut providers: BTreeMap<String, BTreeMap<String, String>> =
            serde_json::from_slice(bytes).map_err(|error| {
                BridgeError::config(format!(
                    "Invalid provider settings at line {}, column {}",
                    error.line(),
                    error.column(),
                ))
            })?;
        let mut client_id = |provider: &str| {
            providers
                .remove(provider)
                .map(|mut fields| {
                    fields.remove("client_id").filter(|id| !id.trim().is_empty()).ok_or_else(|| {
                        BridgeError::config(format!("Missing client_id for {provider}"))
                    })
                })
                .transpose()
        };
        Ok(Self {
            dropbox_app_key: client_id("dropbox")?,
            onedrive_client_id: client_id("onedrive")?,
        })
    }

    pub fn storage_providers(&self) -> Vec<BridgeCloudProvider> {
        let mut providers = Vec::new();
        if self.dropbox_app_key.is_some() {
            providers.push(BridgeCloudProvider::Dropbox);
        }
        if self.onedrive_client_id.is_some() {
            providers.push(BridgeCloudProvider::OneDrive);
        }
        providers.push(BridgeCloudProvider::S3);
        providers
    }
}
