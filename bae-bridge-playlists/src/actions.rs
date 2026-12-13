//! The calls that make, change and play a playlist.

use bae_bridge_shared::track_lists::{picked_tracks, PickList, PickedTracksError};
use bae_bridge_shared::{BridgeError, BridgePlayOutcome, BridgeTrackList};

use crate::{BridgeEntryPlace, BridgeInsertPlace, BridgePlaylists, BridgeSharing};

impl BridgePlaylists {
    /// Makes a playlist holding `tracks` in the list's order, from its first
    /// write, and returns its id.
    async fn create(
        &self,
        name: &str,
        sharing: BridgeSharing,
        tracks: bae_records::TrackList,
    ) -> Result<String, bae_members::collections::CollectionError> {
        let ids = self.library.ids();
        let positions = bae_members::Profiles::minted_positions(ids, &tracks);
        let playlist = self
            .library
            .profiles()
            .create_playlist(ids.new_id(), name, sharing.into_core(), positions, tracks)
            .await?;
        Ok(playlist.id.to_string())
    }

    /// Adds `tracks` to the end of the playlist in the list's order, in one
    /// write.
    async fn append(
        &self,
        playlist: uuid::Uuid,
        tracks: bae_records::TrackList,
    ) -> Result<(), bae_members::collections::CollectionError> {
        let positions = bae_members::Profiles::minted_positions(self.library.ids(), &tracks);
        self.library.profiles().append_playlist_entries(playlist, positions, tracks).await
    }

    /// The tracks a person picked in `list`, as the list an add names them by.
    async fn picked(
        &self,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> Result<bae_records::TrackList, BridgeError> {
        picked_tracks(&self.library, PickList::from_bridge(list)?, track_ids)
            .await
            .map_err(PickedTracksError::<BridgeError>::Order)
            .map_err(BridgeError::from)
    }
}

/// The id the app names a playlist or one of its entries by.
fn parsed(id: &str) -> Result<uuid::Uuid, BridgeError> {
    id.parse().map_err(BridgeError::config)
}

forward! { BridgePlaylists: async this => {
    fn create_playlist(name: String, sharing: BridgeSharing, track_ids: Vec<String>) -> String {
        Ok(this.create(&name, sharing, track_ids.into()).await?)
    }

    /// Make a playlist holding the tracks a person picked in `list`, in the
    /// order the list shows them. A pick the library lacks is left out.
    fn create_playlist_of_picked(
        list: BridgeTrackList,
        name: String,
        sharing: BridgeSharing,
        track_ids: Vec<String>,
    ) -> String {
        let tracks = this.picked(list, track_ids).await?;
        Ok(this.create(&name, sharing, tracks).await?)
    }

    fn play_playlist(
        playlist_id: String,
        start_position_id: Option<String>,
        shuffle: bool,
    ) -> BridgePlayOutcome {
        let start = start_position_id.as_deref().map(parsed).transpose()?;
        let played = this.play(parsed(&playlist_id)?, start, shuffle).await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    fn edit_playlist(id: String, name: String, sharing: BridgeSharing) -> () {
        let profiles = this.library.profiles();
        Ok(profiles.edit_playlist(parsed(&id)?, &name, sharing.into_core()).await?)
    }

    fn delete_playlist(id: String) -> () {
        Ok(this.library.profiles().delete_playlist(parsed(&id)?).await?)
    }

    fn append_playlist_entry(playlist: String, track: String) -> String {
        let position = this.library.ids().new_id();
        this.library.profiles().append_playlist_entry(parsed(&playlist)?, position, track).await?;
        Ok(position.to_string())
    }

    /// Add the tracks a person picked in `list` to the end of the playlist,
    /// in the order the list shows them, in one write. A pick the library
    /// lacks fails the write, which adds none of them.
    fn append_picked_to_playlist(
        playlist: String,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> () {
        let playlist = parsed(&playlist)?;
        let tracks = this.picked(list, track_ids).await?;
        Ok(this.append(playlist, tracks).await?)
    }

    /// Add `track_ids` to the end of the playlist, in the order given, in one
    /// write. A track the library lacks fails the write, which adds none of
    /// them.
    fn append_tracks_to_playlist(playlist: String, track_ids: Vec<String>) -> () {
        Ok(this.append(parsed(&playlist)?, track_ids.into()).await?)
    }

    /// Add `track_ids` at `place` in the playlist, in the order given, in one
    /// write. A track the library lacks, or a place beside an entry the
    /// playlist no longer holds, fails the write, which adds none of them.
    fn insert_tracks_into_playlist(
        playlist: String,
        track_ids: Vec<String>,
        place: BridgeInsertPlace,
    ) -> () {
        let playlist = parsed(&playlist)?;
        let tracks = bae_records::TrackList::from(track_ids);
        let positions = bae_members::Profiles::minted_positions(this.library.ids(), &tracks);
        let place = place.into_core()?;
        let profiles = this.library.profiles();
        Ok(profiles.insert_playlist_entries(playlist, positions, tracks, place).await?)
    }

    fn remove_playlist_entry(playlist: String, position: String) -> () {
        let profiles = this.library.profiles();
        Ok(profiles.remove_playlist_entry(parsed(&playlist)?, parsed(&position)?).await?)
    }

    fn move_playlist_entry(playlist: String, position: String, place: BridgeEntryPlace) -> () {
        let playlist = parsed(&playlist)?;
        let position = parsed(&position)?;
        let place = place.into_core()?;
        Ok(this.library.profiles().move_playlist_entry(playlist, position, place).await?)
    }
} }
