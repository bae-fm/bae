/// A storage transition available from the release "Storage…" sheet.
/// Mirrors `bae_types::release_storage::ReleaseStorageAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageAction {
    Upload,
    Pin,
    Unpin,
    MoveToThisDevice,
}

impl BridgeReleaseStorageAction {
    pub fn from_core(value: bae_types::release_storage::ReleaseStorageAction) -> Self {
        use bae_types::release_storage::ReleaseStorageAction as A;
        match value {
            A::Upload => Self::Upload,
            A::MoveToThisDevice => Self::MoveToThisDevice,
            A::Pin => Self::Pin,
            A::Unpin => Self::Unpin,
        }
    }
}

impl BridgeReleaseStorageAction {
    fn transfer_loc_key(self) -> &'static str {
        match self {
            Self::Pin => "core.transfer.action.pin",
            Self::Unpin => "core.transfer.action.unpin",
            Self::Upload => "core.transfer.action.upload",
            Self::MoveToThisDevice => "core.transfer.action.move_to_this_device",
        }
    }
}

/// Localization key for a transfer's present-continuous progress verb
/// ("Pinning for offline"). The UI resolves it against the `Core` table.
#[uniffi::export]
pub fn bridge_transfer_action_key(action: BridgeReleaseStorageAction) -> String {
    action.transfer_loc_key().to_string()
}
