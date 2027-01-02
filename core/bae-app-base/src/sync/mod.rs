//! bae's sync boundary around coven.
//!
//! coven owns sync, keys, storage and database connections; bae's shared
//! rows, the columns that reference coven's files and its kinds of file are
//! declared with the schema, in `bae_records::synced`.

/// Why a code a person entered can't be used.
#[derive(Debug, thiserror::Error)]
pub enum DecodeCodeError {
    #[error(transparent)]
    Code(#[from] coven::CodeError),
    #[error("this build cannot use {0:?}, the cloud provider that the code names")]
    ProviderUnavailable(coven::CloudProvider),
}

impl DecodeCodeError {
    /// The class of failure the screens name.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Code(_) => bae_diagnostics::UiErrorCategory::Config,
            Self::ProviderUnavailable(_) => bae_diagnostics::UiErrorCategory::Storage(
                coven::StorageFailure::ProviderUnavailable,
            ),
        }
    }
}

/// What a code a person entered holds: typed in the groups it shows in or
/// pasted, as [`bae_members::membership::entered`] reads it. `providers` are
/// the cloud providers this build can use; a code for another one is refused.
pub fn decode_code_info(
    text: &str,
    providers: &[coven::CloudProvider],
) -> Result<coven::CodeInfo, DecodeCodeError> {
    let info = coven::decode_code_info(&bae_members::membership::entered(text))?;
    let provider = info.metadata().cloud_provider;
    if !providers.contains(&provider) {
        return Err(DecodeCodeError::ProviderUnavailable(provider));
    }
    Ok(info)
}

/// Where the S3 key that a code's library needs comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeS3Key {
    /// The library's provider takes no S3 key.
    Unused,
    /// bae has it: every S3 invite and an S3 pairing's QR code hold it, and a
    /// saved restore code can have it saved beside it.
    Held,
    /// The person types it.
    Typed,
}

impl CodeS3Key {
    /// For a code the person scanned or typed.
    pub fn of(metadata: &coven::CodeMetadata) -> Self {
        Self::on(metadata.cloud_provider, metadata.carries_s3_key)
    }

    /// For a restore code saved in the person's keychain.
    pub fn of_saved(saved: &coven::SavedRestoreCode) -> Self {
        Self::on(saved.location.provider(), saved.has_s3_credentials)
    }

    fn on(provider: coven::CloudProvider, held: bool) -> Self {
        match provider {
            coven::CloudProvider::S3 if held => Self::Held,
            coven::CloudProvider::S3 => Self::Typed,
            coven::CloudProvider::Dropbox
            | coven::CloudProvider::OneDrive
            | coven::CloudProvider::CloudKit
            | coven::CloudProvider::OwnComputer
            | coven::CloudProvider::StorageService => Self::Unused,
        }
    }
}
