use super::AlbumsServices;
use crate::live_reads;
use crate::types::BridgeAlbumDetailRequest;
use bae_bridge_shared::live_reads::LiveDetail;

impl AlbumsServices {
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
        live_reads::subscribe_release_details(
            self.library.manager(),
            self.library.store(),
            self.library.person_downloads().looking_at_release(),
        )
    }

    /// The title of the page of an album the library lacks as it changes; see
    /// [`live_reads::subscribe_lacked_album_title`].
    pub fn subscribe_lacked_album_title(&self) -> LiveDetail<String> {
        live_reads::subscribe_lacked_album_title(self.library.manager(), self.library.store())
    }

    /// The page of an album the library lacks as it changes; see
    /// [`live_reads::subscribe_lacked_album`].
    pub fn subscribe_lacked_album(&self) -> LiveDetail<crate::types::BridgeLackedAlbum> {
        live_reads::subscribe_lacked_album(
            self.library.manager(),
            self.library.store(),
            self.library.person_downloads().looking_at_lacked_page(),
        )
    }

    /// A track's Credits as they change; see
    /// [`live_reads::subscribe_track_credits`].
    pub fn subscribe_track_credits(&self) -> LiveDetail<crate::types::BridgeTrackCredits> {
        live_reads::subscribe_track_credits(self.library.manager(), self.library.store())
    }
}
