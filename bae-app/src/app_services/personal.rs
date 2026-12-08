use super::*;
use bae_members::collections::{CollectionError, RatingTarget, Stars};
use bae_members::profiles::{ProfileError, Sharing};

/// Setting this person's avatar failed: the picked image, or the
/// profile's write.
#[derive(Debug, thiserror::Error)]
pub enum AvatarError {
    /// The image picked for an avatar cannot be decoded or resized.
    #[error("the avatar image failed: {detail}")]
    Image { detail: String },
    /// Resizing the avatar ran apart from its caller and gave no result: it
    /// panicked, which the caller reports as a bug, or its runtime is shutting
    /// down.
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
    #[error(transparent)]
    Profile(#[from] ProfileError),
}

impl AvatarError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Image { .. } => C::Config,
            Self::Unfinished(_) => C::Internal,
            Self::Profile(error) => error.category(),
        }
    }
}

impl AppServices {
    delegate_async!(profiles, rename_profile => rename_profile(name: &str) -> Result<(), bae_members::profiles::ProfileError>);
    delegate_async!(profiles, set_history_sharing => set_history_sharing(sharing: bae_members::profiles::HistorySharing) -> Result<(), bae_members::profiles::ProfileError>);

    /// Set this person's avatar to the image in `bytes`, downscaled to the
    /// JPEG bae stores for covers and artist pictures, or clear it with `None`.
    pub async fn set_avatar(&self, bytes: Option<Vec<u8>>) -> Result<(), AvatarError> {
        let avatar = match bytes {
            Some(bytes) => {
                // Decoding and re-encoding the image is CPU work.
                let jpeg = self
                    .library
                    .diagnostics()
                    .blocking("resize an avatar", move || {
                        bae_util::stored_image::stored_jpeg(&bytes)
                    })
                    .await?
                    .map_err(|detail| AvatarError::Image { detail })?;
                Some(jpeg)
            }
            None => None,
        };
        Ok(self.library.profiles().set_avatar(avatar).await?)
    }
    delegate_async!(profiles, avatar => avatar(member: coven::MemberId) -> Result<Option<Vec<u8>>, bae_members::profiles::ProfileError>);
    /// Every playlist this device holds, now and after each change.
    pub fn subscribe_playlists(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::playlists::PlaylistList> {
        self.library.manager().values_until_closed(self.library.views().subscribe_playlists())
    }
    /// The person's own playlists, now and after each change: the Add to
    /// playlist menu's targets.
    pub fn subscribe_playlist_add_targets(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::playlists::PlaylistList> {
        self.library
            .manager()
            .values_until_closed(self.library.views().subscribe_playlist_add_targets())
    }
    /// Whether the person can make a playlist, now and after each change.
    pub fn subscribe_can_create_playlist(&self) -> bae_store::live_query::LiveValues<bool> {
        self.library
            .manager()
            .values_until_closed(self.library.views().subscribe_can_create_playlist())
    }
    delegate_values_of!(profiles, subscribe_members_view => subscribe_members_view() -> bae_members::profiles::MembersView);
    delegate_values_of!(profiles, subscribe_member => subscribe_member(member: coven::MemberId) -> Option<bae_members::profiles::Member>);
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
        let positions = (0..tracks.track_count()).map(|_| ids.new_id()).collect();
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
        let positions = (0..tracks.track_count()).map(|_| ids.new_id()).collect();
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
        let positions = (0..tracks.track_count()).map(|_| ids.new_id()).collect();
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
    ) -> bae_views::list_view::ListReads {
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
    ) -> bae_views::LiveListWindow {
        super::list_reads::list_window(
            self.library.manager(),
            self.library.views().subscribe_history_window(filter, window),
            bae_views::history::resolve_history_window,
        )
    }

    /// How many plays History shows under `filter`, with its menu of whose
    /// plays.
    pub fn subscribe_history_count(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        self.library.manager().values_until_closed(
            self.library
                .views()
                .subscribe_history_count(filter)
                .process(|count| Ok(bae_views::history::resolve_history_count(count))),
        )
    }

    /// How many plays History shows under `filter` before the row at `key`.
    pub fn subscribe_history_position(
        &self,
        filter: bae_views::history::HistoryFilter,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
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
