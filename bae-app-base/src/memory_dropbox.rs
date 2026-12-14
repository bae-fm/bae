//! A Dropbox kept in memory, for the phones' build on a desktop host: an
//! Android interaction test keeps a library on it to reach what bae offers only
//! on a provider with accounts, such as cutting off a removed device.

use std::sync::Arc;

use coven::Storage as _;

/// The app key this Dropbox's sign-in sends.
const APP_KEY: &str = "bae-test-dropbox";

/// Where a sign-in sends the person back.
const REDIRECT: &str = "bae-test:/oauth";

/// One device's sign-in to the Dropbox account's shared folder that a
/// process's in-memory storage keeps, which every device signed in this way
/// reaches.
pub struct MemoryDropboxDevice {
    token_endpoint: String,
    connector: Arc<coven::MemoryStorage>,
}

impl MemoryDropboxDevice {
    /// A device whose sign-ins are approved for `account`, or for the folder
    /// owner's own account, with tokens from the server at `token_endpoint`.
    /// The folder is one of `locations`, so a copy of them holds it.
    pub fn new(
        locations: &coven::MemoryLocations,
        token_endpoint: String,
        account: Option<&str>,
    ) -> Result<Self, coven::StorageError> {
        let folder = coven::MemoryStorage::builder()
            .provider(coven::CloudProvider::Dropbox)
            .build()?
            .config();
        let owner = locations.storage(&folder)?;
        let connector = match account {
            Some(account) => coven::MemoryStorage::for_recipient(&owner, account)?,
            None => owner.for_device(),
        };
        Ok(Self { token_endpoint, connector: Arc::new(connector) })
    }

    /// The folder a library sets up as its storage.
    pub fn folder(&self) -> coven::StorageConfig {
        self.connector.config()
    }

    /// `builder`, whose libraries sign in to and reach this device's Dropbox.
    pub fn configure(&self, builder: coven::CovenBuilder) -> coven::CovenBuilder {
        builder
            .oauth_clients(
                coven::OAuthClients::new(
                    Some(coven::DropboxClients::FullDropbox { app_key: APP_KEY.into() }),
                    None,
                )
                .with_token_endpoint(self.token_endpoint.clone()),
            )
            .oauth_presenter(Arc::new(Approval))
            .storage_connector(self.connector.clone())
    }

    /// Whether the folder takes what any device writes to it. While it
    /// doesn't, each write fails as one with no network does, so no change
    /// reaches the folder, and reads still answer.
    pub async fn set_folder_accepts_writes(&self, accepts: bool) {
        let faults = coven::Faults { refuse_writes: !accepts, ..coven::Faults::none() };
        self.connector.set_faults(faults).await;
    }
}

/// Answers each authorization at once with a code, as the person approving it
/// in Dropbox's sheet would.
struct Approval;

#[async_trait::async_trait]
impl coven::OAuthPresenter for Approval {
    fn redirect_uri(&self, _: coven::CloudProvider) -> &str {
        REDIRECT
    }

    async fn present(
        &self,
        authorization_url: &str,
    ) -> Result<coven::SecretText, coven::OAuthError> {
        let url = url::Url::parse(authorization_url)
            .map_err(|error| coven::OAuthError::Presentation(Box::new(error)))?;
        let state = url
            .query_pairs()
            .find(|(name, _)| name == "state")
            .ok_or_else(|| {
                coven::OAuthError::Presentation("the authorization names no state".into())
            })?
            .1;
        Ok(coven::SecretText::new(format!("{REDIRECT}?code=approved&state={state}")))
    }
}

#[cfg(test)]
#[path = "memory_dropbox_tests.rs"]
mod tests;
