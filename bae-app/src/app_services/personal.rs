use super::*;
use bae_people::collections::{CollectionError, RatingTarget, Stars};
use bae_people::people::Sharing;

impl AppServices {
    delegate_async!(people, rename_profile => rename_profile(name: &str) -> Result<(), bae_people::people::ProfileError>);
    delegate_async!(people, set_history_sharing => set_history_sharing(sharing: bae_people::people::HistorySharing) -> Result<(), bae_people::people::ProfileError>);
    delegate_async!(manager, set_avatar => set_avatar(bytes: Option<Vec<u8>>) -> Result<(), bae_library::people::AvatarError>);
    delegate_async!(people, avatar => avatar(person: coven::MemberId) -> Result<Option<Vec<u8>>, bae_people::people::ProfileError>);
    /// Every playlist this device holds, now and after each change.
    pub fn subscribe_playlists(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::playlists::PlaylistListing> {
        self.inner.manager.values_until_closed(self.inner.views.subscribe_playlists())
    }
    delegate_values!(subscribe_people => subscribe_people() -> bae_people::people::PeopleView);
    delegate_values!(subscribe_person => subscribe_person(member: coven::MemberId) -> Option<bae_people::people::Person>);
    delegate_async!(people, set_rating => set_rating(target: RatingTarget, stars: Option<Stars>) -> Result<(), CollectionError>);
    delegate_async!(people, set_hearted => set_hearted(target: RatingTarget, hearted: bool) -> Result<(), CollectionError>);
    /// The library's languages in order, now and after each change.
    pub fn subscribe_library_languages(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_people::people::LibraryLanguagesSettings> {
        self.inner.manager.values_until_closed(self.inner.people.subscribe_library_languages())
    }
    delegate_async!(people, set_library_languages => set_library_languages(languages: Vec<String>) -> Result<(), bae_people::people::LibraryLanguageError>);
    delegate_async!(people, set_rating_system => set_rating_system(items: bae_people::people::RatedItems, system: bae_people::people::RatingSystem) -> Result<(), bae_people::people::RatingSystemError>);
    /// How the library shows ratings, now and after each change.
    pub fn subscribe_rating_systems(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_people::people::RatingSystemsSettings> {
        self.inner.manager.values_until_closed(self.inner.people.subscribe_rating_systems())
    }
    delegate_async!(manager, create_playlist => create_playlist(name: &str, sharing: Sharing, tracks: bae_records::TrackList) -> Result<uuid::Uuid, CollectionError>);
    delegate_async!(people, edit_playlist => edit_playlist(id: uuid::Uuid, name: &str, sharing: Sharing) -> Result<(), CollectionError>);
    delegate_async!(people, delete_playlist => delete_playlist(id: uuid::Uuid) -> Result<(), CollectionError>);
    delegate_async!(manager, append_playlist_entry => append_playlist_entry(playlist: uuid::Uuid, track: String) -> Result<uuid::Uuid, CollectionError>);
    delegate_async!(manager, append_playlist_entries => append_playlist_entries(playlist: uuid::Uuid, tracks: bae_records::TrackList) -> Result<(), CollectionError>);
    delegate_async!(manager, insert_playlist_entries => insert_playlist_entries(playlist: uuid::Uuid, tracks: bae_records::TrackList, place: bae_people::collections::InsertPlace) -> Result<(), CollectionError>);
    delegate_async!(people, remove_playlist_entry => remove_playlist_entry(playlist: uuid::Uuid, position: uuid::Uuid) -> Result<(), CollectionError>);
    delegate_async!(people, move_playlist_entry => move_playlist_entry(playlist: uuid::Uuid, position: uuid::Uuid, place: bae_people::collections::EntryPlace) -> Result<(), CollectionError>);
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
                services.inner.views.history_key_at(filter, position).await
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
            &self.inner.manager,
            self.inner.views.subscribe_history_window(filter, window),
            bae_views::history::resolve_history_window,
        )
    }

    /// How many plays History shows under `filter`, with its menu of whose
    /// plays.
    pub fn subscribe_history_count(
        &self,
        filter: bae_views::history::HistoryFilter,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        self.inner.manager.values_until_closed(
            self.inner
                .views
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
            &self.inner.manager,
            self.inner.views.subscribe_history_position(filter, key),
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
        let entries =
            self.inner.people.playlist_entries(id).await.map_err(PlayPlaylistError::Entries)?;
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
