use super::super::*;

/// A storage setup that ended undone, and why: its line says storage isn't
/// set up and to set it up again.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUndoneStorageSetup {
    /// Which setup it was, for dismissing it.
    pub operation: i64,
    pub error: BridgeError,
}
