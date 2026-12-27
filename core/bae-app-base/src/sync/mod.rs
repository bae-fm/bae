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
    let provider = match &info {
        coven::CodeInfo::Restore(metadata) => metadata.cloud_provider,
        coven::CodeInfo::Pairing(pairing) => pairing.metadata.cloud_provider,
        coven::CodeInfo::Invite(invite) => invite.metadata.cloud_provider,
    };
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
    /// The code holds it, as every S3 invite and an S3 pairing's QR code do.
    InCode,
    /// The person types it.
    Typed,
}

impl CodeS3Key {
    pub fn of(metadata: &coven::CodeMetadata) -> Self {
        match metadata.cloud_provider {
            coven::CloudProvider::S3 if metadata.carries_s3_key => Self::InCode,
            coven::CloudProvider::S3 => Self::Typed,
            coven::CloudProvider::Dropbox
            | coven::CloudProvider::OneDrive
            | coven::CloudProvider::CloudKit => Self::Unused,
        }
    }
}
