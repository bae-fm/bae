//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer, work, or folder that failed import validation.

use super::*;
use crate::live_reads;
use bae_library::LiveDetail;
use bae_views::album_detail::{
    AlbumDetail, AlbumDetailRequest, ArtistDetail, ComposerDetail, ReleaseDetail, ReleaseDetails,
    TrackCredits, WorkDetail,
};

impl AppServices {
    /// The detail view's album as it changes; see
    /// [`live_reads::subscribe_album_detail`].
    pub fn subscribe_album_detail(&self) -> LiveDetail<AlbumDetail, AlbumDetailRequest> {
        live_reads::subscribe_album_detail(&self.inner.manager, &self.inner.views)
    }

    /// The detail view's release as it changes; see
    /// [`live_reads::subscribe_release_detail`].
    pub fn subscribe_release_detail(&self) -> LiveDetail<ReleaseDetail> {
        live_reads::subscribe_release_detail(&self.inner.manager, &self.inner.views)
    }

    /// An album's Details as they change; see
    /// [`live_reads::subscribe_release_details`].
    pub fn subscribe_release_details(&self) -> LiveDetail<ReleaseDetails> {
        live_reads::subscribe_release_details(&self.inner.manager, &self.inner.views)
    }

    /// A track's Credits as they change; see
    /// [`live_reads::subscribe_track_credits`].
    pub fn subscribe_track_credits(&self) -> LiveDetail<TrackCredits> {
        live_reads::subscribe_track_credits(&self.inner.manager, &self.inner.views)
    }

    /// The artist detail view's artist as it changes; see
    /// [`live_reads::subscribe_artist_detail`].
    pub fn subscribe_artist_detail(&self) -> LiveDetail<ArtistDetail> {
        live_reads::subscribe_artist_detail(&self.inner.manager, &self.inner.views)
    }

    /// The person page's header as it changes; see
    /// [`live_reads::subscribe_person_head`].
    pub fn subscribe_person_head(&self) -> LiveDetail<bae_views::person_page::PersonHead> {
        live_reads::subscribe_person_head(&self.inner.manager, &self.inner.views)
    }

    /// The text the person editor's fields show as it changes; another
    /// person or language is a new request on the same read.
    pub fn subscribe_person_edit_text(
        &self,
    ) -> LiveDetail<
        bae_views::person_editor::PersonEditText,
        bae_views::person_editor::PersonEditTextRequest,
    > {
        live_reads::subscribe_person_edit_text(&self.inner.manager, &self.inner.views)
    }

    /// The composer detail view's composer as it changes; see
    /// [`live_reads::subscribe_composer_detail`].
    pub fn subscribe_composer_detail(&self) -> LiveDetail<ComposerDetail> {
        live_reads::subscribe_composer_detail(&self.inner.manager, &self.inner.views)
    }

    /// The work detail view's work as it changes; see
    /// [`live_reads::subscribe_work_detail`].
    pub fn subscribe_work_detail(&self) -> LiveDetail<WorkDetail> {
        live_reads::subscribe_work_detail(&self.inner.manager, &self.inner.views)
    }

    /// The playlist page's playlist as it changes; see
    /// [`live_reads::subscribe_playlist_detail`].
    pub fn subscribe_playlist_detail(&self) -> LiveDetail<bae_views::playlists::PlaylistDetail> {
        live_reads::subscribe_playlist_detail(&self.inner.manager, &self.inner.views)
    }

    /// The folder that failed validation the import pane looks into, as it
    /// changes; another folder is a new key on the same read.
    #[cfg(desktop)]
    pub fn subscribe_invalid_candidate(
        &self,
    ) -> LiveDetail<bae_import::InvalidCandidateDetail, bae_import::CandidateKey> {
        live_reads::detail_read(
            &self.inner.manager,
            self.inner.import.subscribe_invalid_candidate(None),
            |detail| detail,
        )
    }
}
