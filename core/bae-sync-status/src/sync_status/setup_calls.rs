//! Setting storage up: the calls that choose where a library syncs to, each
//! run under the status's rules for the setups before it and the failed start
//! before it, and the values a setup's screen shows of one.

use bae_store::{DbError, StorageSetupSteps};

use super::SyncStatus;

/// Whether a storage setup running `step` is past its point of no return:
/// creating the library in storage, or recording changed access. From there
/// coven finishes it rather than undoing it, so its screen offers no Cancel.
pub fn storage_setup_finishing(step: &coven::StorageSetupStep) -> bool {
    matches!(
        step,
        coven::StorageSetupStep::CreatingStore | coven::StorageSetupStep::RecordingAccess
    )
}

/// The share a storage setup's bar fills to while it runs `progress`'s
/// step: a loading step's share of its units done, or `None` for every other
/// step, which is one unit, so its bar moves without a count.
pub fn storage_setup_share(progress: &coven::Progress<coven::StorageSetupStep>) -> Option<f64> {
    match progress.step {
        coven::StorageSetupStep::Loading(_) => {
            bae_types::progress::step_share(progress.done, progress.total)
        }
        _ => None,
    }
}

/// S3 configuration data a person typed, for [`SyncStatus::save_s3_config`].
pub struct S3ConfigData {
    pub bucket: String,
    pub region: String,
    pub endpoint: Option<String>,
    pub access_key: String,
    pub secret_key: String,
    pub profile: Option<coven::S3Profile>,
}

/// The S3 location these fields name: `endpoint` is parsed here, the one
/// place a typed endpoint becomes a URL.
pub fn s3_location(
    bucket: String,
    region: String,
    endpoint: Option<String>,
    profile: Option<coven::S3Profile>,
) -> Result<coven::StorageConfig, url::ParseError> {
    let endpoint = endpoint.map(|value| value.parse()).transpose()?;
    Ok(coven::StorageConfig::S3 { bucket, region, endpoint, profile })
}

impl S3ConfigData {
    /// The coven location these settings name, and the key that reaches it.
    pub fn into_location(
        self,
    ) -> Result<(coven::StorageConfig, coven::S3Credentials), url::ParseError> {
        Ok((
            s3_location(self.bucket, self.region, self.endpoint, self.profile)?,
            coven::S3Credentials {
                access_key_id: self.access_key,
                secret_access_key: coven::SecretText::new(self.secret_key),
            },
        ))
    }
}

/// What using a new S3 key came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessKeyOutcome {
    /// The library uses the new key. `replaced` names the key the library
    /// recorded before, which the person deletes in the provider's console;
    /// none when the library already recorded the new key.
    Saved { replaced: Option<String> },
    /// S3 storage refused the key: it doesn't know the key, or the key
    /// can't read and write the library's storage. Nothing changed.
    Refused,
    /// The person cancelled while bae checked the key. Nothing changed.
    Cancelled,
    /// Anything else. Nothing changed, unless the caught-up history refused
    /// the key's record after the key was taken, as for a removed member.
    Failed(bae_diagnostics::UiError),
}

impl AccessKeyOutcome {
    fn of(result: Result<coven::AccessKeyUsed, coven::UseAccessKeyError>) -> Self {
        use coven::{StorageCheckError as Check, StorageFailure as F, UseAccessKeyError as E};
        let refused = |error: &coven::StorageError| {
            matches!(error.failure(), F::Authentication | F::PermissionDenied)
        };
        match result {
            Ok(used) => Self::Saved { replaced: used.replaced },
            Err(E::Cancelled) => Self::Cancelled,
            Err(E::Check(Check::Storage(error) | Check::ProviderCheck { source: error, .. }))
                if refused(&error) =>
            {
                Self::Refused
            }
            Err(error) => Self::Failed(bae_diagnostics::UiError::of(
                bae_diagnostics::use_access_key_category(&error),
                &bae_diagnostics::ByCause(&error),
            )),
        }
    }
}

/// Why a storage setup call failed.
#[derive(Debug, thiserror::Error)]
pub enum SetupCallError {
    /// The status's rows, or the storage the call reads, could not be read
    /// or written; for the setups before it, nothing was set up.
    #[error(transparent)]
    Database(#[from] DbError),
    /// coven's setup failed or was refused.
    #[error(transparent)]
    Setup(#[from] coven::StorageSetupError),
    /// coven could not read the library's storage.
    #[error(transparent)]
    Sync(#[from] coven::SyncError),
    /// The S3 endpoint typed is no address.
    #[error("invalid S3 endpoint: {0}")]
    InvalidEndpoint(#[source] url::ParseError),
    /// The call asks what the library cannot do: a sign-in for a provider
    /// that has no account, or for a library with no storage.
    #[error("{0}")]
    Unsupported(String),
}

impl SyncStatus {
    /// Set S3 up as the library's storage, telling `steps` each step coven
    /// runs.
    pub async fn save_s3_config(
        &self,
        data: S3ConfigData,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, SetupCallError> {
        let (storage, credentials) =
            data.into_location().map_err(SetupCallError::InvalidEndpoint)?;
        self.heard_setup(self.store.setup_s3_storage(
            storage,
            credentials.access_key_id,
            credentials.secret_access_key,
            steps,
        ))
        .await
    }

    /// Check the S3 key `access_key_id` with the library's S3 storage and,
    /// once the check passes, use it in place of the one this person's
    /// access records. `cancel` stops the check; once it passed, the call
    /// finishes.
    pub async fn use_access_key(
        &self,
        access_key_id: String,
        secret_access_key: coven::SecretText,
        cancel: &tokio::sync::watch::Receiver<bool>,
    ) -> AccessKeyOutcome {
        AccessKeyOutcome::of(
            self.store.use_access_key(access_key_id, secret_access_key, cancel).await,
        )
    }

    /// Sign in to an account provider before choosing a new location on it.
    /// bae registers a Full Dropbox app, since a household's library lives in
    /// a folder its members share.
    #[cfg(feature = "oauth-providers")]
    pub async fn sign_in(&self, provider: coven::CloudProvider) -> Result<(), SetupCallError> {
        let access = match provider {
            coven::CloudProvider::Dropbox => {
                coven::OAuthAccess::Dropbox(coven::DropboxAccess::FullDropbox)
            }
            coven::CloudProvider::OneDrive => coven::OAuthAccess::OneDrive,
            coven::CloudProvider::S3
            | coven::CloudProvider::CloudKit
            | coven::CloudProvider::OwnComputer
            | coven::CloudProvider::StorageService => {
                return Err(SetupCallError::Unsupported(format!(
                    "{provider:?} has no account sign-in"
                )))
            }
        };
        self.store.authenticate(access).await?;
        Ok(())
    }

    /// Sign in again to the provider this library's location is on, with the
    /// access that location needs, and reconnect the location with the new
    /// sign-in. iCloud's account signs in with the system, so its location is
    /// set up again.
    #[cfg(feature = "oauth-providers")]
    pub async fn sign_in_again(
        &self,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, SetupCallError> {
        let storage = self.store.storage_config().await?.ok_or_else(|| {
            SetupCallError::Unsupported("signing in again needs a library with storage".into())
        })?;
        if matches!(storage, coven::StorageConfig::CloudKit { .. }) {
            return self.use_cloudkit(steps).await;
        }
        let access = storage.oauth_access().ok_or_else(|| {
            SetupCallError::Unsupported(format!(
                "{:?} storage has no account sign-in",
                storage.provider()
            ))
        })?;
        self.store.authenticate(access).await?;
        self.setup_oauth_storage(storage, steps).await
    }

    #[cfg(feature = "oauth-providers")]
    pub async fn setup_oauth_storage(
        &self,
        storage: coven::StorageConfig,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, SetupCallError> {
        self.heard_setup(self.store.setup_oauth_storage(storage, steps)).await
    }

    pub async fn use_cloudkit(
        &self,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, SetupCallError> {
        self.heard_setup(self.store.setup_cloudkit_storage(steps)).await
    }

    /// Make this computer the one that keeps the library: its storage becomes
    /// a folder here. Only a desktop serves one to the library's other
    /// devices, so only its setup calls this.
    pub async fn keep_on_this_computer(
        &self,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, SetupCallError> {
        self.heard_setup(self.store.setup_own_computer_storage(steps)).await
    }

    /// Run a storage setup call. Every setup that ended before it is
    /// acknowledged first, since the new attempt supersedes what they said:
    /// when that fails, the setup is refused before it starts, with nothing
    /// done and no restore code to hide, and a retry is safe. The call
    /// acknowledges nothing after it: one that returned `Ok` left a settled
    /// row, which says nothing and goes when the library opens; one that
    /// failed left its undone row, which repeats the error the call returned
    /// and stays until the person dismisses it or a later setup is begun.
    ///
    /// Dropping the call, as leaving a setup's screen does, cancels the
    /// setup: coven runs a dropped setup to its end, with nobody waiting
    /// for it. A setup past its point of no return finishes anyway.
    ///
    /// A setup starts sync inside coven, so the failed start before it ends
    /// as the setup begins.
    async fn heard_setup<T>(
        &self,
        setup: impl std::future::Future<Output = Result<T, coven::StorageSetupError>>,
    ) -> Result<T, SetupCallError> {
        self.acknowledge_storage_setups().await?;
        self.clear_sync_start_failure().await?;
        let mut dropped = CancelSetupOnDrop { store: &self.store, returned: false };
        let result = setup.await;
        dropped.returned = true;
        Ok(result?)
    }
}

/// Cancels the storage setup a call runs when the call is dropped before it
/// returns: see [`SyncStatus::heard_setup`].
struct CancelSetupOnDrop<'a> {
    store: &'a bae_store::Store,
    returned: bool,
}

impl Drop for CancelSetupOnDrop<'_> {
    fn drop(&mut self) {
        if !self.returned {
            let answer = self.store.cancel_storage_setup();
            tracing::info!(?answer, "a dropped storage setup call cancelled its setup");
        }
    }
}

#[cfg(test)]
#[path = "setup_calls_tests.rs"]
mod tests;
