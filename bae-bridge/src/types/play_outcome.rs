//! What a play command did, as the app that sent it is told.

impl From<crate::PlayPlaylistError> for super::BridgeError {
    fn from(error: crate::PlayPlaylistError) -> Self {
        match error {
            crate::PlayPlaylistError::Entries(error) => error.into(),
            crate::PlayPlaylistError::Play(error) => error.into(),
        }
    }
}
