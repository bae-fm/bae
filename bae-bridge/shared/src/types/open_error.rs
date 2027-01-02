use super::{BridgeError, BridgeStoredAt};

/// Why a library did not open. Each case names the one thing the app offers
/// next, and carries the `BridgeError` a surface shows for it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum BridgeOpenError {
    /// bae can't use this device's copy of the library's data, and the
    /// library has storage: the app offers to reset the copy from there in
    /// place of Retry.
    #[error("{error}")]
    ResetOffered { from: BridgeStoredAt, error: Box<BridgeError> },
    /// A reset of this device's copy is unfinished, and `error` is why bae
    /// could not finish it from there.
    #[error("{error}")]
    ResetUnfinished { from: BridgeStoredAt, error: Box<BridgeError> },
    /// A restore of this device's copy is unfinished or was given up, and
    /// `error` is why bae could not finish it: the app asks for the person's
    /// current restore code.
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

impl BridgeOpenError {
    /// Why the library did not open.
    pub fn error(&self) -> &BridgeError {
        match self {
            Self::ResetOffered { error, .. } | Self::ResetUnfinished { error, .. } => error,
            Self::RestoreUnfinished { error }
            | Self::DeletionUnfinished { error }
            | Self::KeychainLocked { error }
            | Self::Failed { error } => error,
        }
    }
}
