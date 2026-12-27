use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeStorageFailure};

/// What the storage provider refused or lacks, when that is why a call failed.
pub(crate) fn storage_failure(error: &BridgeError) -> Option<&BridgeStorageFailure> {
    match error {
        BridgeError::Diagnostic { category: BridgeErrorCategory::Storage { failure }, .. } => {
            Some(failure)
        }
        _ => None,
    }
}
