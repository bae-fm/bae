use bae_bridge_shared::BridgeStorageLocation;

#[derive(Clone, uniffi::Record)]
pub struct BridgeStorageSetup {
    pub location: BridgeStorageLocation,
    pub restore_code: String,
}
impl BridgeStorageSetup {
    pub(crate) fn from_core(value: coven::StorageSetup) -> Result<Self, bae_store::DbError> {
        Ok(Self {
            location: BridgeStorageLocation::from_core(value.connection.storage)?,
            restore_code: value.restore_code.as_str().to_string(),
        })
    }
}

/// What cancelling the running storage setup did. Mirrors
/// `coven::SetupCancellation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSetupCancellation {
    /// The setup hadn't reached its point of no return: it undoes what it
    /// wrote, and its call fails as cancelled.
    Undoing,
    /// The setup is past its point of no return, and finishes: Cancel no
    /// longer applies to it.
    Finishing,
    /// No setup was running.
    NoSetup,
}
mirror_enum! {
    BridgeSetupCancellation = coven::SetupCancellation,
    from_core: pub(crate) fn,
    variants: { Undoing, Finishing, NoSetup },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeStorageFolder {
    pub name: String,
    pub location: BridgeStorageLocation,
}
#[cfg(feature = "oauth-providers")]
impl BridgeStorageFolder {
    pub(crate) fn from_core(value: coven::StorageFolder) -> Result<Self, bae_store::DbError> {
        Ok(Self { name: value.name, location: BridgeStorageLocation::from_core(value.storage)? })
    }
}
