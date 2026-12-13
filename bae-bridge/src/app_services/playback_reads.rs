//! The playback values on [`AppServices`], with the playing track's display
//! read live from the library, the timeline, and the receivers the cast picker
//! lists.

use super::*;
use crate::reads::playback;

impl AppServices {
    /// What playback is doing as its screens show it, read from the
    /// device's `playback_now` row with the playing track's current display:
    /// the first value at once, then one after each write that changes it —
    /// playback's own, or the library's to what the playing track shows.
    /// A track the library no longer holds shows as removed, until playback
    /// moves off it. Where playback is in the track is
    /// [`subscribe_playback_timeline`](Self::subscribe_playback_timeline).
    pub fn subscribe_playback_values(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgePlaybackValues> {
        let manager = self.library.manager();
        manager.values_until_closed(playback::subscribe_playback_values(self.library.store()))
    }

    /// What the system's media controls show: the library's playing track, or
    /// the file the preview player holds, whichever owns them.
    pub fn subscribe_media_control(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeMediaControlPlayback> {
        let manager = self.library.manager();
        manager.values_until_closed(playback::subscribe_media_control(self.library.store()))
    }

    /// What the preview player holds: the first value at once, then one after
    /// each write that changes it.
    pub fn subscribe_preview(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgePreviewState> {
        let manager = self.library.manager();
        manager.values_until_closed(playback::subscribe_preview(self.library.store()))
    }

    /// The person dismissed the failure notice: clear the failure that the
    /// `playback_now` row holds.
    pub async fn dismiss_playback_failure(&self) -> Result<(), bae_store::DbError> {
        bae_playback::tables::dismiss_playback_failure(self.library.store()).await
    }

    /// The parts of the playing track whose bytes this device holds, as
    /// fractions of its length, which change as its bytes arrive and as its
    /// buffer drops what playback has passed.
    pub fn follow_track_buffered(&self) -> bae_playback::TrackBufferedFollow {
        self.library.playback().follow_track_buffered()
    }

    /// Where playback is, as lines to move along, read from the device's
    /// `playback_timeline` row: the first value at once, then one each time
    /// playback leaves a line.
    pub fn subscribe_playback_timeline(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgePlaybackTimeline> {
        let manager = self.library.manager();
        manager.values_until_closed(playback::timeline::subscribe(self.library.store()))
    }

    /// The receivers the cast picker lists, the cast-to receiver first, then
    /// the rest: the first list at once, then one after each write that
    /// changes it.
    #[cfg(feature = "cast")]
    pub fn subscribe_cast_receivers(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeListedCastReceiver>> {
        self.library.manager().values_until_closed(playback::cast::subscribe(self.library.store()))
    }

    /// Whether the cast picker lists nothing: the first answer at once, then
    /// one after each write that changes it.
    #[cfg(feature = "cast")]
    pub fn subscribe_cast_picker_lists_nothing(&self) -> bae_store::live_query::LiveValues<bool> {
        self.library
            .manager()
            .values_until_closed(playback::cast::subscribe_empty(self.library.store()))
    }

    /// List `receivers` as the cast picker's receivers in place of the last
    /// list, in one write.
    pub async fn show_cast_receivers(
        &self,
        receivers: Vec<bae_playback::renderer::CastReceiver>,
    ) -> Result<(), bae_store::DbError> {
        self.library.cast_picker().show(receivers).await
    }
}
