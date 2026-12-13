//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer or work.

use super::*;
use crate::live_reads;
use crate::types::BridgeAlbumDetailRequest;
use bae_bridge_shared::live_reads::LiveDetail;

impl AppServices {
    /// The album page's head as it changes; see
    /// [`live_reads::subscribe_album_head`].
    pub fn subscribe_album_head(&self) -> LiveDetail<crate::types::BridgeAlbumHead> {
        live_reads::subscribe_album_head(self.library.manager(), self.library.store())
    }

    /// The album page's release choices as they change; see
    /// [`live_reads::subscribe_album_release_choices`].
    pub fn subscribe_album_release_choices(
        &self,
    ) -> LiveDetail<crate::types::BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest> {
        live_reads::subscribe_album_release_choices(self.library.manager(), self.library.store())
    }

    /// The release the album page shows as it changes; see
    /// [`live_reads::subscribe_album_release`].
    pub fn subscribe_album_release(
        &self,
    ) -> LiveDetail<crate::types::BridgeRelease, BridgeAlbumDetailRequest> {
        live_reads::subscribe_album_release(self.library.manager(), self.library.store())
    }

    /// The album page's track list as it changes; see
    /// [`live_reads::subscribe_album_track_list`].
    pub fn subscribe_album_track_list(
        &self,
    ) -> LiveDetail<crate::types::BridgeAlbumTrackList, BridgeAlbumDetailRequest> {
        live_reads::subscribe_album_track_list(self.library.manager(), self.library.store())
    }

    /// A release's storage band as it changes; see
    /// [`live_reads::subscribe_release_storage_band`].
    pub fn subscribe_release_storage_band(
        &self,
    ) -> LiveDetail<crate::types::BridgeReleaseStorageBand> {
        live_reads::subscribe_release_storage_band(self.library.manager(), self.library.store())
    }

    /// An album's Details as they change; see
    /// [`live_reads::subscribe_release_details`].
    pub fn subscribe_release_details(&self) -> LiveDetail<crate::types::BridgeReleaseDetails> {
        live_reads::subscribe_release_details(self.library.manager(), self.library.store())
    }

    /// A track's Credits as they change; see
    /// [`live_reads::subscribe_track_credits`].
    pub fn subscribe_track_credits(&self) -> LiveDetail<crate::types::BridgeTrackCredits> {
        live_reads::subscribe_track_credits(self.library.manager(), self.library.store())
    }

    /// The person page's header as it changes; see
    /// [`live_reads::subscribe_person_head`].
    pub fn subscribe_person_head(&self) -> LiveDetail<crate::types::BridgePersonHead> {
        live_reads::subscribe_person_head(self.library.manager(), self.library.store())
    }

    /// The text the person editor's fields show as it changes; another
    /// person or language is a new request on the same read.
    pub fn subscribe_person_edit_text(
        &self,
    ) -> LiveDetail<
        crate::types::BridgePersonEditText,
        bae_bridge_shared::BridgePersonEditTextRequest,
    > {
        live_reads::subscribe_person_edit_text(self.library.manager(), self.library.store())
    }

    /// The work page's head as it changes; see
    /// [`live_reads::subscribe_work_head`].
    pub fn subscribe_work_head(&self) -> LiveDetail<crate::types::BridgeWorkSummary> {
        live_reads::subscribe_work_head(self.library.manager(), self.library.store())
    }

    /// The work page's parts as it changes; see
    /// [`live_reads::subscribe_work_parts`].
    pub fn subscribe_work_parts(&self) -> LiveDetail<Vec<crate::types::BridgeWorkSummary>> {
        live_reads::subscribe_work_parts(self.library.manager(), self.library.store())
    }

    /// The work page's releases as it changes; see
    /// [`live_reads::subscribe_work_releases`].
    pub fn subscribe_work_releases(
        &self,
    ) -> LiveDetail<Vec<crate::types::BridgeWorkReleaseSummary>> {
        live_reads::subscribe_work_releases(self.library.manager(), self.library.store())
    }

    /// The work page's tracks as it changes; see
    /// [`live_reads::subscribe_work_tracks`].
    pub fn subscribe_work_tracks(&self) -> LiveDetail<Vec<crate::types::BridgeListedTrack>> {
        live_reads::subscribe_work_tracks(self.library.manager(), self.library.store())
    }

    /// The work page's sections as it changes; see
    /// [`live_reads::subscribe_work_sections`].
    pub fn subscribe_work_sections(&self) -> LiveDetail<crate::types::BridgeWorkSections> {
        live_reads::subscribe_work_sections(self.library.manager(), self.library.store())
    }

    /// The playlist page's head as it changes; see
    /// [`live_reads::subscribe_playlist_head`].
    pub fn subscribe_playlist_head(&self) -> LiveDetail<bae_views::playlists::PlaylistHead> {
        live_reads::subscribe_playlist_head(self.library.manager(), self.library.views())
    }

    /// The playlist page's entries as they change; see
    /// [`live_reads::subscribe_playlist_entries`].
    pub fn subscribe_playlist_entries(&self) -> LiveDetail<bae_views::playlists::PlaylistEntries> {
        live_reads::subscribe_playlist_entries(self.library.manager(), self.library.views())
    }
}
