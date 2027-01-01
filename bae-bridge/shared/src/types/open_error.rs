use super::{BridgeError, BridgeStoredAt};

/// Why `init_app` could not open a library. Each case names the one thing
/// the app offers next, and carries the `BridgeError` a surface shows for
/// it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum BridgeOpenError {
    /// bae can't use this device's copy of the library's data, and the
    /// library has storage: the app offers to reset the copy from there in
    /// place of Retry.
    #[error("{error}")]
    ResetOffered { from: BridgeStoredAt, error: BridgeError },
    /// A reset of this device's copy stopped partway; only finishing it from
    /// there opens the library, and the app does so at once.
    #[error("{error}")]
    ResetUnfinished { from: BridgeStoredAt, error: BridgeError },
    /// A restore of this device's copy stopped partway; only finishing it
    /// opens the library, and the app does so at once.
    #[error("{error}")]
    RestoreUnfinished { error: BridgeError },
    /// This device is removing the library, and the app offers to finish the
    /// removal.
    #[error("{error}")]
    DeletionUnfinished { error: BridgeError },
    /// The OS keychain refused the library's key for now, as it does while
    /// the person's session is locked: the app opens the library again once
    /// the person unlocks the keychain.
    #[error("{error}")]
    KeychainLocked { error: BridgeError },
    /// Any other failure, among them a library that isn't there and a
    /// cancellation.
    #[error("{error}")]
    Failed { error: BridgeError },
}
