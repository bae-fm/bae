use super::*;
use bae_members::collections::{CollectionError, RatingTarget, Stars};
use bae_members::profiles::Sharing;

impl AppServices {
    delegate_async!(profiles, rename_profile => rename_profile(name: &str) -> Result<(), bae_members::profiles::ProfileError>);
    delegate_async!(profiles, set_history_sharing => set_history_sharing(sharing: bae_members::profiles::HistorySharing) -> Result<(), bae_members::profiles::ProfileError>);

    /// Set this person's avatar to the image in `bytes`, or clear it with
    /// `None`.
    pub async fn set_avatar(
        &self,
        bytes: Option<Vec<u8>>,
    ) -> Result<(), bae_members::profiles::AvatarError> {
        self.library.profiles().set_avatar_image(self.library.diagnostics(), bytes).await
    }
    delegate_async!(profiles, avatar => avatar(member: coven::MemberId) -> Result<Option<Vec<u8>>, bae_members::profiles::ProfileError>);
    /// Every playlist this device holds, now and after each change.
    pub fn subscribe_playlists(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgePlaylistListRow>> {
        let query = crate::reads::playlists::subscribe_playlists(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    /// The person's own playlists, now and after each change: the Add to
    /// playlist menu's targets.
    pub fn subscribe_playlist_add_targets(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgePlaylistCard>> {
        let query = crate::reads::playlists::subscribe_playlist_add_targets(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    /// The number of playlists in the requested listing, now and after each change.
    pub fn subscribe_playlist_count(&self, own: bool) -> bae_store::live_query::LiveValues<u64> {
        let query = crate::reads::playlists::subscribe_playlist_count(self.library.store(), own);
        self.library.manager().values_until_closed(query)
    }
    /// Whether the person can make a playlist, now and after each change.
    pub fn subscribe_can_create_playlist(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeCanCreatePlaylist> {
        let query = crate::reads::playlists::subscribe_can_create_playlist(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    /// The person using this device, the other people, and how many people
    /// and devices the library has, now and after each change.
    pub fn subscribe_members_view(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeMembersView> {
        let query = crate::reads::members::subscribe_members_view(self.library.store());
        self.library.manager().values_until_closed(query)
    }
    /// The person with member id `member`, now and after each change.
    pub fn subscribe_member(
        &self,
        member: coven::MemberId,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeLibraryMember>> {
        let query = crate::reads::members::subscribe_member(self.library.store(), member);
        self.library.manager().values_until_closed(query)
    }
    delegate_async!(profiles, set_rating => set_rating(target: RatingTarget, stars: Option<Stars>) -> Result<(), CollectionError>);
    delegate_async!(profiles, set_hearted => set_hearted(target: RatingTarget, hearted: bool) -> Result<(), CollectionError>);
    delegate_async!(profiles, set_library_languages => set_library_languages(languages: Vec<String>) -> Result<(), bae_members::profiles::LibraryLanguageError>);
    delegate_async!(profiles, set_rating_system => set_rating_system(items: bae_members::profiles::RatedItems, system: bae_members::profiles::RatingSystem) -> Result<(), bae_members::profiles::RatingSystemError>);
    /// How the library shows ratings, now and after each change.
    pub fn subscribe_rating_systems(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_members::profiles::RatingSystemsSettings> {
        self.library
            .manager()
            .values_until_closed(self.library.profiles().subscribe_rating_systems())
    }
    /// Makes a playlist holding `tracks` in the list's order, from its first
    /// write, and returns its id.
    pub async fn create_playlist(
        &self,
        name: &str,
        sharing: Sharing,
        tracks: bae_records::TrackList,
    ) -> Result<uuid::Uuid, CollectionError> {
        let ids = self.library.ids();
        let positions = bae_members::Profiles::minted_positions(ids, &tracks);
        let playlist = self
            .library
            .profiles()
            .create_playlist(ids.new_id(), name, sharing, positions, tracks)
            .await?;
        Ok(playlist.id)
    }
    delegate_async!(profiles, edit_playlist => edit_playlist(id: uuid::Uuid, name: &str, sharing: Sharing) -> Result<(), CollectionError>);
    delegate_async!(profiles, delete_playlist => delete_playlist(id: uuid::Uuid) -> Result<(), CollectionError>);
    pub async fn append_playlist_entry(
        &self,
        playlist: uuid::Uuid,
        track: String,
    ) -> Result<uuid::Uuid, CollectionError> {
        let position = self.library.ids().new_id();
        self.library.profiles().append_playlist_entry(playlist, position, track).await?;
        Ok(position)
    }
    /// Adds `tracks` to the end of the playlist in the list's order, in one
    /// write.
    pub async fn append_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        tracks: bae_records::TrackList,
    ) -> Result<(), CollectionError> {
        let ids = self.library.ids();
        let positions = bae_members::Profiles::minted_positions(ids, &tracks);
        self.library.profiles().append_playlist_entries(playlist, positions, tracks).await
    }
    /// Adds `tracks` at `place` in the playlist in the list's order, in one
    /// write.
    pub async fn insert_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        tracks: bae_records::TrackList,
        place: bae_members::collections::InsertPlace,
    ) -> Result<(), CollectionError> {
        let ids = self.library.ids();
        let positions = bae_members::Profiles::minted_positions(ids, &tracks);
        self.library.profiles().insert_playlist_entries(playlist, positions, tracks, place).await
    }
    delegate_async!(profiles, remove_playlist_entry => remove_playlist_entry(playlist: uuid::Uuid, position: uuid::Uuid) -> Result<(), CollectionError>);
    delegate_async!(profiles, move_playlist_entry => move_playlist_entry(playlist: uuid::Uuid, position: uuid::Uuid, place: bae_members::collections::EntryPlace) -> Result<(), CollectionError>);
}

impl AppServices {
    /// History's reads under `filter`: everyone's plays, or one person's.
    pub fn history_list(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> crate::lists::ListReads {
        super::list_reads::list_reads(
            self,
            move |services, window| services.subscribe_history_window(filter, window),
            move |services, key| services.subscribe_history_position(filter, key),
            move |services, position| async move {
                services.library.views().history_key_at(filter, position).await
            },
        )
    }

    /// One window of History's plays under `filter`, newest first.
    pub fn subscribe_history_window(
        &self,
        filter: bae_views::history::HistoryFilter,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        super::list_reads::list_window(
            self.library.manager(),
            self.library.views().subscribe_history_window(filter, window),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::History),
        )
    }

    /// How many plays History shows under `filter`, with its menu of whose
    /// plays.
    pub fn subscribe_history_count(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.library.manager().values_until_closed(
            self.library
                .views()
                .subscribe_history_count(filter)
                .process(|count| Ok(crate::lists::resolve_history_count(count))),
        )
    }

    /// How many plays History shows under `filter` before the row at `key`.
    pub fn subscribe_history_position(
        &self,
        filter: bae_views::history::HistoryFilter,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        super::list_reads::list_position(
            self.library.manager(),
            self.library.views().subscribe_history_position(filter, key),
        )
    }
}

/// Why a playlist play has no outcome to tell.
#[derive(Debug, thiserror::Error)]
pub enum PlayPlaylistError {
    #[error("couldn't read the playlist: {0}")]
    Entries(#[source] bae_store::DbError),
    #[error(transparent)]
    Play(#[from] bae_playback::PlayError),
}

impl AppServices {
    /// Play a playlist's tracks as a list in the playlist's order, from the
    /// entry `start` names or from the first, or shuffled when `shuffle`. An
    /// entry the playlist no longer holds as `start` plays nothing and
    /// answers start missing; a playlist without entries answers nothing to
    /// play.
    pub async fn play_playlist(
        &self,
        id: uuid::Uuid,
        start: Option<uuid::Uuid>,
        shuffle: bool,
    ) -> Result<bae_playback::PlayOutcome, PlayPlaylistError> {
        let entries = self
            .library
            .profiles()
            .playlist_entries(id)
            .await
            .map_err(PlayPlaylistError::Entries)?;
        let start_index = match start {
            None => 0,
            Some(position) => {
                match entries.iter().position(|entry| entry.position_id == position) {
                    Some(index) => index,
                    None => return Ok(bae_playback::PlayOutcome::StartMissing),
                }
            }
        };
        let track_ids: Vec<String> = entries.into_iter().map(|entry| entry.track_id).collect();
        let start = if shuffle {
            bae_playback::tables::TracksStart::Shuffled
        } else {
            bae_playback::tables::TracksStart::Index(start_index)
        };
        Ok(self.playback_play_tracks(track_ids.into(), start).await?)
    }
}
