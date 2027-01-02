//! Onboarding records and opaque ownership of a store returned by coven.
use crate::{BridgeHost, BridgeLibrary};
use bae_bridge_shared::{
    BridgeCloudProvider, BridgeError, BridgeOAuthAccess, BridgeStorageLocation,
};
use std::sync::Arc;

/// The places this build offers a person who sets up sync, in the order that
/// its list shows them. iCloud takes an Apple device. A desktop can keep the
/// library itself.
#[uniffi::export]
pub fn available_cloud_providers() -> Vec<BridgeCloudProvider> {
    vec![
        #[cfg(all(feature = "cloudkit", target_vendor = "apple"))]
        BridgeCloudProvider::CloudKit,
        #[cfg(feature = "oauth-providers")]
        BridgeCloudProvider::Dropbox,
        #[cfg(feature = "oauth-providers")]
        BridgeCloudProvider::OneDrive,
        BridgeCloudProvider::S3,
        #[cfg(desktop)]
        BridgeCloudProvider::OwnComputer,
    ]
}

/// Where a library can be stored for this build to use it: each provider it
/// sets up, and a computer that keeps the library, which each device reaches,
/// also one that can't keep a library itself. A code for a library stored
/// elsewhere, such as at bae cloud, is refused.
pub fn usable_cloud_providers() -> Vec<BridgeCloudProvider> {
    let mut providers = available_cloud_providers();
    if !providers.contains(&BridgeCloudProvider::OwnComputer) {
        providers.push(BridgeCloudProvider::OwnComputer);
    }
    providers
}

impl crate::BridgeLibraryListing {
    /// Converts core's listing and keeps its libraries in core's order.
    pub(crate) fn from_core(listing: bae_app_dir::LibraryListing) -> Result<Self, BridgeError> {
        let bae_app_dir::LibraryListing { libraries, active_neighbors } = listing;
        let has_libraries = !libraries.is_empty();
        Ok(Self {
            has_libraries,
            libraries: libraries
                .into_iter()
                .map(BridgeLibrary::from_core_info)
                .collect::<Result<_, _>>()?,
            active_neighbors: active_neighbors.map(crate::BridgeLibraryNeighbors::from_core),
        })
    }
}

impl BridgeLibrary {
    pub(crate) fn from_core_info(info: bae_app_dir::LibraryInfo) -> Result<Self, BridgeError> {
        let bae_app_dir::LibraryInfo { id, name, path, is_active, state, kept_here } = info;
        let offered = state.offers_open();
        let path = path
            .to_str()
            .ok_or_else(|| {
                BridgeError::config(format!("Library path is not UTF-8: {}", path.display()))
            })?
            .to_owned();
        let state = match state {
            bae_app_dir::LibraryState::Openable(_) if kept_here => {
                crate::types::BridgeLibraryState::Openable {
                    storage: Some(BridgeStorageLocation::KEPT_HERE),
                }
            }
            // One library's damaged record leaves the others listed.
            bae_app_dir::LibraryState::Openable(storage) => {
                match storage.map(BridgeStorageLocation::from_core).transpose() {
                    Ok(storage) => crate::types::BridgeLibraryState::Openable { storage },
                    Err(error) => crate::types::BridgeLibraryState::Unreadable {
                        error: BridgeError::from(error),
                    },
                }
            }
            bae_app_dir::LibraryState::Unreadable(error) => {
                crate::types::BridgeLibraryState::Unreadable {
                    error: BridgeError::from_core(error),
                }
            }
            bae_app_dir::LibraryState::NameUnreadable => {
                crate::types::BridgeLibraryState::NameUnreadable
            }
            bae_app_dir::LibraryState::ResetUnfinished(storage) => {
                match bae_sync_status::StoredAt::of(&storage, kept_here) {
                    Ok(from) => {
                        let from = bae_bridge_shared::BridgeStoredAt::from_core(from);
                        crate::types::BridgeLibraryState::ResetUnfinished {
                            line: from.reset_unfinished(),
                            from,
                        }
                    }
                    Err(error) => crate::types::BridgeLibraryState::Unreadable {
                        error: BridgeError::from(error),
                    },
                }
            }
            bae_app_dir::LibraryState::RestoreUnfinished => {
                crate::types::BridgeLibraryState::RestoreUnfinished {
                    line_key: bae_bridge_shared::bridge_error_category_key(
                        bae_bridge_shared::BridgeErrorCategory::ReplacementUnfinished {
                            by: bae_bridge_shared::BridgeReplacedBy::Restore,
                        },
                    ),
                }
            }
            bae_app_dir::LibraryState::DeletionUnfinished => {
                crate::types::BridgeLibraryState::DeletionUnfinished {
                    line_key: bae_bridge_shared::bridge_error_category_key(
                        bae_bridge_shared::BridgeErrorCategory::DeletionUnfinished,
                    ),
                }
            }
        };
        let offers_open =
            offered && !matches!(state, crate::types::BridgeLibraryState::Unreadable { .. });
        Ok(Self { id, name, path, is_active, offers_open, kept_here, state })
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCodeMetadata {
    pub library_id: String,
    pub member_id: String,
    pub provider: BridgeCloudProvider,
    /// Where the code's library is stored, with the account it was made for;
    /// none when a computer keeps it that had served no device yet as it made
    /// the code, which then lacks its name.
    pub location: Option<BridgeStorageLocation>,
    pub oauth_access: Option<BridgeOAuthAccess>,
    /// Where the library's S3 key comes from: the app asks for it when the
    /// person types it.
    pub s3_key: BridgeCodeS3Key,
}

/// Where the S3 key that a code's library needs comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCodeS3Key {
    /// The library's provider takes no S3 key.
    Unused,
    /// bae has it: every S3 invite and an S3 pairing's QR code hold it, and a
    /// saved restore code can have it saved beside it.
    Held,
    /// The person types it.
    Typed,
}
bae_mirror::mirror_enum! {
    BridgeCodeS3Key = bae_app_base::sync::CodeS3Key,
    from_core: pub(crate) fn,
    variants: { Unused, Held, Typed },
}
impl BridgeCodeMetadata {
    pub(crate) fn from_core(value: coven::CodeMetadata) -> Self {
        let s3_key = BridgeCodeS3Key::from_core(bae_app_base::sync::CodeS3Key::of(&value));
        Self {
            library_id: value.store_id.to_string(),
            member_id: value.member.to_string(),
            provider: BridgeCloudProvider::from_core(value.cloud_provider),
            location: BridgeStorageLocation::of_code(value.location),
            s3_key,
            oauth_access: value.oauth_access.map(BridgeOAuthAccess::from_core),
        }
    }
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeCodeInfo {
    Restore {
        metadata: BridgeCodeMetadata,
    },
    Invite {
        invite: BridgeInviteInfo,
    },
    /// The code another of the person's own devices shows to add this one.
    Pairing {
        metadata: BridgeCodeMetadata,
    },
}
/// What an invite tells before connecting: the library's name as the invite
/// carried it, and the name of the admin who made it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeInviteInfo {
    pub metadata: BridgeCodeMetadata,
    pub library_name: String,
    /// The inviting admin's name, for the screens that say whom to tell the
    /// code and whom the join waits for.
    pub inviter: String,
}
impl BridgeInviteInfo {
    pub(crate) fn from_core(value: coven::InviteInfo) -> Self {
        Self {
            metadata: BridgeCodeMetadata::from_core(value.metadata),
            library_name: value.store_name,
            inviter: value.inviter,
        }
    }
}
#[uniffi::export]
pub fn decode_code_info(code: String) -> Result<BridgeCodeInfo, BridgeError> {
    decode_code_info_for(code, &usable_cloud_providers())
}

/// [`decode_code_info`] for a Rust app that can use `providers`, fewer than
/// this build's: a code for another one is refused.
pub fn decode_code_info_for(
    code: String,
    providers: &[BridgeCloudProvider],
) -> Result<BridgeCodeInfo, BridgeError> {
    let providers: Vec<_> = providers.iter().cloned().map(BridgeCloudProvider::into_core).collect();
    let info = bae_app_base::sync::decode_code_info(&code, &providers).map_err(|error| {
        BridgeError::categorized(error.category(), &bae_diagnostics::ByCause(&error))
    })?;
    Ok(match info {
        coven::CodeInfo::Pairing(pairing) => {
            BridgeCodeInfo::Pairing { metadata: BridgeCodeMetadata::from_core(pairing.metadata) }
        }
        coven::CodeInfo::Restore(metadata) => {
            BridgeCodeInfo::Restore { metadata: BridgeCodeMetadata::from_core(metadata) }
        }
        coven::CodeInfo::Invite(invite) => {
            BridgeCodeInfo::Invite { invite: BridgeInviteInfo::from_core(invite) }
        }
    })
}

/// A restore code or invite as a code field shows it: in groups of four with
/// a space between, whether it was typed in groups or run together.
#[uniffi::export]
pub fn code_in_groups(text: String) -> String {
    bae_members::membership::grouped(&text)
}

/// A restore code or invite as a code field holds it, to pass on: the spaces
/// and line breaks of its groups dropped.
#[uniffi::export]
pub fn code_as_entered(text: String) -> String {
    bae_members::membership::entered(&text)
}

/// A store a create, restore, join or device reset left open, held until an
/// open hands it to the library it opens. Released before that, its store is
/// closed on a thread the host waits for before opening or removing the store
/// again, as a released [`crate::AppHandle`]'s is.
#[derive(uniffi::Object)]
pub struct OpenedLibrary {
    store: coven::StoreId,
    /// The open store, until an open takes it; a failed open leaves it here.
    handle: std::sync::Mutex<Option<coven::CovenHandle>>,
    host: Arc<BridgeHost>,
}
impl OpenedLibrary {
    pub(crate) fn new(handle: coven::CovenHandle, host: Arc<BridgeHost>) -> Self {
        Self { store: handle.store_id(), handle: std::sync::Mutex::new(Some(handle)), host }
    }
}
#[uniffi::export]
impl OpenedLibrary {
    pub fn library_id(&self) -> String {
        self.store.to_string()
    }

    /// Open the library on the store, which the library then owns. Once one
    /// open has, the store is no longer this object's to open again. A failed
    /// open returns the `BridgeOpenError` case that names what the app offers
    /// next, as an open by id does.
    pub fn open(
        &self,
        restore_playback: bool,
    ) -> Result<Arc<crate::AppHandle>, bae_bridge_shared::BridgeOpenError> {
        let mut held = self.handle.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let handle = held.as_ref().ok_or_else(|| bae_bridge_shared::BridgeOpenError::Failed {
            error: BridgeError::from(bae_app_base::LibraryError::Internal(
                "this library was already opened".to_string(),
            )),
        })?;
        let opened = self.host.open_prepared(handle.clone(), restore_playback)?;
        *held = None;
        Ok(opened)
    }
}

impl Drop for OpenedLibrary {
    fn drop(&mut self) {
        let held = self.handle.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        if let Some(handle) = held {
            self.host.close_released(handle);
        }
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
