use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStars {
    One,
    Two,
    Three,
    Four,
    Five,
}

mirror_enum! { BridgeStars = bae_members::collections::Stars,
    from_core: pub fn, into_core: pub fn,
    variants: { One, Two, Three, Four, Five },
}

impl From<bae_members::profiles::ProfileError> for BridgeError {
    fn from(error: bae_members::profiles::ProfileError) -> Self {
        Self::categorized(error.category(), &error)
    }
}

impl From<bae_members::profiles::AvatarError> for BridgeError {
    fn from(error: bae_members::profiles::AvatarError) -> Self {
        Self::categorized(error.category(), &error)
    }
}

impl From<bae_members::profiles::LibraryLanguageError> for BridgeError {
    fn from(error: bae_members::profiles::LibraryLanguageError) -> Self {
        Self::categorized(error.category(), &error)
    }
}

impl From<bae_members::profiles::RatingSystemError> for BridgeError {
    fn from(error: bae_members::profiles::RatingSystemError) -> Self {
        Self::categorized(error.category(), &error)
    }
}

impl From<bae_members::collections::CollectionError> for BridgeError {
    fn from(error: bae_members::collections::CollectionError) -> Self {
        Self::categorized(error.category(), &error)
    }
}

impl From<bae_store::DbError> for BridgeError {
    fn from(error: bae_store::DbError) -> Self {
        Self::categorized(bae_diagnostics::database_category(&error), &error)
    }
}
