use super::*;
use crate::types::*;
use bae_bridge_shared::{BridgePlayOutcome, BridgeStars, BridgeTrackList};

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
    fn create_playlist(name: String, sharing: BridgeSharing, track_ids: Vec<String>) -> String { Ok(this.services.create_playlist(&name,sharing.into_core(),track_ids.into()).await?.to_string()) }
    /// Make a playlist holding the tracks a person picked in `list`, in the order the list shows them. A pick the library lacks is left out.
    fn create_playlist_of_picked(list: BridgeTrackList, name: String, sharing: BridgeSharing, track_ids: Vec<String>) -> String { Ok(this.services.create_playlist_of_picked(crate::pick_list(list)?, &name, sharing.into_core(), track_ids).await?.to_string()) }
    fn play_playlist(playlist_id: String, start_position_id: Option<String>, shuffle: bool) -> BridgePlayOutcome {
        let start = start_position_id.map(|id| id.parse().map_err(BridgeError::config)).transpose()?;
        Ok(BridgePlayOutcome::from_core(this.services.play_playlist(playlist_id.parse().map_err(BridgeError::config)?, start, shuffle).await?))
    }
    fn edit_playlist(id: String, name: String, sharing: BridgeSharing) -> () { Ok(this.services.edit_playlist(id.parse().map_err(BridgeError::config)?,&name,sharing.into_core()).await?) }
    fn delete_playlist(id: String) -> () { Ok(this.services.delete_playlist(id.parse().map_err(BridgeError::config)?).await?) }
    fn append_playlist_entry(playlist: String, track: String) -> String { Ok(this.services.append_playlist_entry(playlist.parse().map_err(BridgeError::config)?,track).await?.to_string()) }
    /// Add the tracks a person picked in `list` to the end of the playlist, in the order the list shows them, in one write. A pick the library lacks fails the write, which adds none of them.
    fn append_picked_to_playlist(playlist: String, list: BridgeTrackList, track_ids: Vec<String>) -> () { Ok(this.services.append_picked_to_playlist(playlist.parse().map_err(BridgeError::config)?, crate::pick_list(list)?, track_ids).await?) }
    /// Add `track_ids` to the end of the playlist, in the order given, in one write. A track the library lacks fails the write, which adds none of them.
    fn append_tracks_to_playlist(playlist: String, track_ids: Vec<String>) -> () { Ok(this.services.append_playlist_entries(playlist.parse().map_err(BridgeError::config)?,track_ids.into()).await?) }
    /// Add `track_ids` at `place` in the playlist, in the order given, in one write. A track the library lacks, or a place beside an entry the playlist no longer holds, fails the write, which adds none of them.
    fn insert_tracks_into_playlist(playlist: String, track_ids: Vec<String>, place: BridgeInsertPlace) -> () { Ok(this.services.insert_playlist_entries(playlist.parse().map_err(BridgeError::config)?,track_ids.into(),place.into_core()?).await?) }
    fn remove_playlist_entry(playlist: String, position: String) -> () { Ok(this.services.remove_playlist_entry(playlist.parse().map_err(BridgeError::config)?,position.parse().map_err(BridgeError::config)?).await?) }
    fn move_playlist_entry(playlist: String, position: String, place: BridgeEntryPlace) -> () { Ok(this.services.move_playlist_entry(playlist.parse().map_err(BridgeError::config)?,position.parse().map_err(BridgeError::config)?,place.into_core()?).await?) }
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
    /// Every playlist this device holds, now and after each change.
    pub fn subscribe_playlists(&self) -> std::sync::Arc<crate::PlaylistsSubscription> {
        crate::screens::playlists(self.services.subscribe_playlists(), self.runtime.clone())
    }

    /// The person's own playlists, now and after each change: the Add to
    /// playlist menu's targets.
    pub fn subscribe_playlist_add_targets(
        &self,
    ) -> std::sync::Arc<crate::PlaylistAddTargetsSubscription> {
        crate::screens::playlist_add_targets(
            self.services.subscribe_playlist_add_targets(),
            self.runtime.clone(),
        )
    }

    /// Counts all visible playlists, or only the person's own playlists when `own` is true.
    pub fn subscribe_playlist_count(
        &self,
        own: bool,
    ) -> std::sync::Arc<crate::PlaylistCountSubscription> {
        crate::screens::playlist_count(
            self.services.subscribe_playlist_count(own),
            self.runtime.clone(),
        )
    }

    /// Whether the person can make a playlist, now and after each change.
    pub fn subscribe_can_create_playlist(
        &self,
    ) -> std::sync::Arc<crate::CanCreatePlaylistSubscription> {
        crate::screens::can_create_playlist(
            self.services.subscribe_can_create_playlist(),
            self.runtime.clone(),
        )
    }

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
