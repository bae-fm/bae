use super::*;
use crate::types::*;
use bae_bridge_shared::BridgeStars;

forward! { AppHandle: async this => {
    fn rename_profile(name: String) -> () { Ok(this.services.rename_profile(&name).await?) }
    fn set_history_sharing(sharing: BridgeHistorySharing) -> () { Ok(this.services.set_history_sharing(sharing.into_core()).await?) }
    fn set_avatar(bytes: Option<Vec<u8>>) -> () { Ok(this.services.set_avatar(bytes).await?) }
    fn avatar(member: String) -> Option<Vec<u8>> { Ok(this.services.avatar(bae_bridge_shared::from_app::member(&member)?).await?) }
    fn set_rating(target: BridgeRatingTarget, stars: Option<BridgeStars>) -> () { Ok(this.services.set_rating(target.into_core(), stars.map(BridgeStars::into_core)).await?) }
    /// Turn this person's heart on an album or a track on or off: a heart is five stars and no heart is no rating.
    fn set_hearted(target: BridgeRatingTarget, hearted: bool) -> () { Ok(this.services.set_hearted(target.into_core(), hearted).await?) }
    /// Show the ratings of `items` with `system`, for everyone in the library. Only an admin can: coven refuses anyone else's change.
    /// Make `languages` the library's languages, in that order, for everyone. Only an admin can: coven refuses anyone else's change.
    fn set_library_languages(languages: Vec<String>) -> () { Ok(this.services.set_library_languages(languages).await?) }
    fn set_rating_system(items: BridgeRatedItems, system: BridgeRatingSystem) -> () { Ok(this.services.set_rating_system(items.into_core(), system.into_core()).await?) }
    fn library_name() -> String { Ok(this.services.library_name().await?) }
} }

/// Whether a name typed for a library, profile or playlist is blank, which
/// core refuses.
#[uniffi::export]
pub fn entered_name_is_blank(text: String) -> bool {
    bae_store::EnteredName::parse(&text).is_err()
}

#[uniffi::export]
impl AppHandle {
    /// How the library shows ratings, now and after each change.
    pub fn subscribe_rating_systems(&self) -> std::sync::Arc<crate::RatingSystemsSubscription> {
        crate::screens::rating_systems(
            self.services.subscribe_rating_systems(),
            self.runtime.clone(),
        )
    }

    /// The library's name, now and after each rename.
    pub fn subscribe_library_name(&self) -> std::sync::Arc<crate::LibraryNameSubscription> {
        crate::screens::library_name(self.services.subscribe_library_name(), self.runtime.clone())
    }
}

#[cfg(test)]
#[path = "personal_tests.rs"]
mod tests;
