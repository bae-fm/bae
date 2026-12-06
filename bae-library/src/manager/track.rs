//! Track domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    /// Resolve a mix of album and track IDs into track IDs. An album expands to the
    /// tracks of its primary release, its lowest-ordered one.
    pub async fn resolve_to_track_ids(&self, ids: &[String]) -> Result<Vec<String>, LibraryError> {
        self.records.track_ids_of_albums_and_tracks(ids).await?.map_err(
            |bae_records::UnknownTrackSource(id)| {
                LibraryError::TrackMapping(format!("ID not found as album or track: {id}"))
            },
        )
    }

    /// Follow the queue's status as its screens show it.
    pub fn subscribe_queue_status(
        &self,
    ) -> coven::LiveQuery<bae_playback::QueueStatus, bae_store::DbError> {
        bae_playback::tables::subscribe_queue_status(&self.store)
    }

    /// Follow Up Next as its screens show it.
    pub fn subscribe_up_next(
        &self,
    ) -> coven::LiveQuery<Vec<bae_playback::QueueItem>, bae_store::DbError> {
        bae_playback::tables::subscribe_up_next(&self.store)
    }

    /// Follow the tracks after the playing one as a system media session
    /// lists them: Up Next, then the context lane's, at most `limit` in all.
    pub fn subscribe_session_up_next(
        &self,
        limit: u64,
    ) -> coven::LiveQuery<Vec<bae_playback::QueueItem>, bae_store::DbError> {
        bae_playback::tables::subscribe_session_up_next(&self.store, limit)
    }

    /// Follow one window of the upcoming tracks, the tracks from one on in
    /// the order the context lane reads in (`shuffled` picks which).
    pub fn subscribe_upcoming_window(
        &self,
        shuffled: bool,
        initial: bae_store::ListWindow,
    ) -> coven::ReconfigurableLiveQuery<
        bae_store::ListWindow,
        bae_store::WindowRead<bae_playback::QueueItem>,
        bae_store::DbError,
    > {
        bae_playback::tables::subscribe_upcoming_window(&self.store, shuffled, initial)
    }

    /// Follow how many tracks come after the playing one.
    pub fn subscribe_upcoming_count(
        &self,
        shuffled: bool,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        bae_playback::tables::subscribe_upcoming_count(&self.store, shuffled)
    }

    /// Follow how many upcoming tracks come before the row at `key`.
    pub fn subscribe_upcoming_position(
        &self,
        shuffled: bool,
        key: bae_store::list_windows::OrderKey,
    ) -> coven::ReconfigurableLiveQuery<bae_store::list_windows::OrderKey, u64, bae_store::DbError>
    {
        bae_playback::tables::subscribe_upcoming_position(&self.store, shuffled, key)
    }

    /// The key of the upcoming track at `position`, or of the last one;
    /// `None` when nothing is upcoming.
    pub async fn upcoming_key_at(
        &self,
        shuffled: bool,
        position: u64,
    ) -> Result<Option<bae_store::list_windows::OrderKey>, bae_store::DbError> {
        bae_playback::tables::upcoming_key_at(&self.store, shuffled, position).await
    }

    /// Test-only. Production reads audio format as part of the resolved track-audio
    /// / playback-info aggregates below, never standalone.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_audio_format_by_track_id(
        &self,
        track_id: &str,
    ) -> Result<Option<bae_records::DbAudioFormat>, LibraryError> {
        Ok(self.records.find_audio_format_by_track_id(track_id).await?)
    }

    /// What playback decides a side or disc pause with about a track: its
    /// release and side as the library holds them now. Resolved here so
    /// `PlaybackService` never sees a `DbTrack`.
    pub async fn get_playback_track_info(
        &self,
        track_id: &str,
    ) -> Result<bae_playback::PlaybackTrackInfo, LibraryError> {
        bae_playback::PlaybackTrackInfo::read(&self.records, track_id)
            .await?
            .ok_or_else(|| LibraryError::TrackMapping(format!("Track not found: {track_id}")))
    }

    /// What surfaces show of a track, as the library holds it now.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_track_display(
        &self,
        track_id: &str,
    ) -> Result<bae_playback::TrackDisplay, LibraryError> {
        bae_playback::tables::track_display(&self.store, track_id)
            .await?
            .ok_or_else(|| LibraryError::TrackMapping(format!("Track not found: {track_id}")))
    }

    /// Follow where playback is, as the surfaces that move the position on
    /// themselves read it.
    pub fn subscribe_playback_timeline(
        &self,
    ) -> coven::LiveQuery<bae_playback::PlaybackTimeline, bae_store::DbError> {
        bae_playback::tables::subscribe_playback_timeline(&self.store)
    }

    /// Follow what playback is doing as its screens show it; a track the
    /// library no longer holds shows as removed.
    pub fn subscribe_now_playing(
        &self,
    ) -> coven::LiveQuery<bae_playback::NowPlayingValues, bae_store::DbError> {
        bae_playback::tables::subscribe_now_playing(&self.store)
    }

    /// Follow what the system's media controls show.
    pub fn subscribe_media_control(
        &self,
    ) -> coven::LiveQuery<bae_playback::MediaControlPlayback, bae_store::DbError> {
        bae_playback::tables::subscribe_media_control(&self.store)
    }

    /// Follow what the preview player holds.
    pub fn subscribe_preview(
        &self,
    ) -> coven::LiveQuery<bae_playback::PreviewState, bae_store::DbError> {
        bae_playback::tables::subscribe_preview(&self.store)
    }
}

#[cfg(test)]
#[path = "track_tests.rs"]
mod tests;
