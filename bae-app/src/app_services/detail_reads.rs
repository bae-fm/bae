//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer or work.

use super::*;
use crate::live_reads;
use bae_library::LiveDetail;
use bae_views::album_detail::{
    AlbumDetailRequest, AlbumHead, AlbumRelease, AlbumReleaseChoices, AlbumTrackList,
    ReleaseDetails, TrackCredits, WorkDetail,
};

impl AppServices {
    /// The album page's head as it changes; see
    /// [`live_reads::subscribe_album_head`].
    pub fn subscribe_album_head(&self) -> LiveDetail<AlbumHead> {
        live_reads::subscribe_album_head(&self.library.manager(), &self.library.views())
    }

    /// The album page's release choices as they change; see
    /// [`live_reads::subscribe_album_release_choices`].
    pub fn subscribe_album_release_choices(
        &self,
    ) -> LiveDetail<AlbumReleaseChoices, AlbumDetailRequest> {
        live_reads::subscribe_album_release_choices(&self.library.manager(), &self.library.views())
    }

    /// The release the album page shows as it changes; see
    /// [`live_reads::subscribe_album_release`].
    pub fn subscribe_album_release(&self) -> LiveDetail<AlbumRelease, AlbumDetailRequest> {
        live_reads::subscribe_album_release(&self.library.manager(), &self.library.views())
    }

    /// The album page's track list as it changes; see
    /// [`live_reads::subscribe_album_track_list`].
    pub fn subscribe_album_track_list(&self) -> LiveDetail<AlbumTrackList, AlbumDetailRequest> {
        live_reads::subscribe_album_track_list(&self.library.manager(), &self.library.views())
    }

    /// A release's storage band as it changes; see
    /// [`live_reads::subscribe_release_storage_band`].
    pub fn subscribe_release_storage_band(
        &self,
    ) -> LiveDetail<bae_views::release_storage_band::ReleaseStorageBand> {
        live_reads::subscribe_release_storage_band(&self.library.manager(), &self.library.views())
    }

    /// An album's Details as they change; see
    /// [`live_reads::subscribe_release_details`].
    pub fn subscribe_release_details(&self) -> LiveDetail<ReleaseDetails> {
        live_reads::subscribe_release_details(&self.library.manager(), &self.library.views())
    }

    /// A track's Credits as they change; see
    /// [`live_reads::subscribe_track_credits`].
    pub fn subscribe_track_credits(&self) -> LiveDetail<TrackCredits> {
        live_reads::subscribe_track_credits(&self.library.manager(), &self.library.views())
    }

    /// The person page's header as it changes; see
    /// [`live_reads::subscribe_person_head`].
    pub fn subscribe_person_head(&self) -> LiveDetail<bae_views::person_page::PersonHead> {
        live_reads::subscribe_person_head(&self.library.manager(), &self.library.views())
    }

    /// The text the person editor's fields show as it changes; another
    /// person or language is a new request on the same read.
    pub fn subscribe_person_edit_text(
        &self,
    ) -> LiveDetail<
        bae_views::person_editor::PersonEditText,
        bae_views::person_editor::PersonEditTextRequest,
    > {
        live_reads::subscribe_person_edit_text(&self.library.manager(), &self.library.views())
    }

    /// The work detail view's work as it changes; see
    /// [`live_reads::subscribe_work_detail`].
    pub fn subscribe_work_detail(&self) -> LiveDetail<WorkDetail> {
        live_reads::subscribe_work_detail(&self.library.manager(), &self.library.views())
    }

    /// The playlist page's head as it changes; see
    /// [`live_reads::subscribe_playlist_head`].
    pub fn subscribe_playlist_head(&self) -> LiveDetail<bae_views::playlists::PlaylistHead> {
        live_reads::subscribe_playlist_head(&self.library.manager(), &self.library.views())
    }

    /// The playlist page's entries as they change; see
    /// [`live_reads::subscribe_playlist_entries`].
    pub fn subscribe_playlist_entries(&self) -> LiveDetail<bae_views::playlists::PlaylistEntries> {
        live_reads::subscribe_playlist_entries(&self.library.manager(), &self.library.views())
    }
}
