//! The restore codes saved for the person, and which of them a device offers
//! to restore.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};

/// The restore codes saved for the person (iCloud Keychain on Apple, this
/// phone's Block Store on Android) for libraries not already in `coven`, this
/// device's installation: a library this device has is opened, not restored.
/// An entry coven can't restore from is listed as unreadable, with its
/// library's id and why, so the person can delete it. A phone without Google
/// Play services has no Block Store and keeps no saved codes, so it lists
/// none. A bug coven's calls carry back is reported to `diagnostics`.
pub async fn saved_restore_codes(
    coven: &coven::Coven,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Vec<coven::SavedRestoreEntry>, SavedRestoreCodesError> {
    let codes = match coven
        .saved_restore_codes()
        .await
        .map_err(|error| coven::task::reported(diagnostics, error))
    {
        Err(error) if keeps_no_saved_codes(&error) => {
            tracing::info!("this device keeps no saved restore codes: it has no Block Store");
            Vec::new()
        }
        listed => listed.map_err(Box::new)?,
    };
    restorable_codes(codes, coven, diagnostics).await
}

/// Delete the restore code saved for `store`, and the S3 key beside it. A
/// device with nowhere to keep codes has none to delete. A bug coven's call
/// carries back is reported to `diagnostics`.
pub(crate) async fn forget_saved_restore_code(
    coven: &coven::Coven,
    diagnostics: &bae_diagnostics::Diagnostics,
    store: coven::StoreId,
) -> Result<(), SavedRestoreCodesError> {
    match coven
        .forget_saved_restore_code(store)
        .await
        .map_err(|error| coven::task::reported(diagnostics, error))
    {
        Err(error) if keeps_no_saved_codes(&error) => Ok(()),
        forgotten => Ok(forgotten.map_err(Box::new)?),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SavedRestoreCodesError {
    #[error(transparent)]
    Keychain(#[from] Box<coven::BootstrapError>),
    #[error(transparent)]
    Stores(#[from] Box<coven::StoreListError>),
}

impl TypedError for SavedRestoreCodesError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, SavedRestoreCodesError { Keychain, Stores }));
        match self {
            Self::Keychain(error) => fields.cause(error.as_ref()),
            Self::Stores(error) => fields.cause(error.as_ref()),
        }
    }
}

impl SavedRestoreCodesError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Keychain(error) => bae_diagnostics::bootstrap_category(error),
            Self::Stores(error) => bae_diagnostics::store_list_category(error),
        }
    }
}

impl coven::task::CarriesBug for SavedRestoreCodesError {
    fn bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Keychain(error) => error.bug(),
            Self::Stores(error) => error.bug(),
        }
    }
}

/// Whether a call on the saved codes failed only because this device has
/// nowhere to keep them: coven answers `Unsupported` there, which says the
/// device keeps no saved codes, not that the call failed.
fn keeps_no_saved_codes(error: &coven::BootstrapError) -> bool {
    matches!(error, coven::BootstrapError::SecureStorage(coven::KeyError::Unsupported))
}

async fn restorable_codes(
    codes: Vec<coven::SavedRestoreEntry>,
    coven: &coven::Coven,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<Vec<coven::SavedRestoreEntry>, SavedRestoreCodesError> {
    let here: std::collections::HashSet<_> = coven
        .stores()
        .await
        .map_err(|error| Box::new(coven::task::reported(diagnostics, error)))?
        .into_iter()
        .map(|store| store.id())
        .collect();
    Ok(codes.into_iter().filter(|code| !here.contains(&code.store_id())).collect())
}

#[cfg(test)]
#[path = "saved_restore_codes_tests.rs"]
mod tests;
