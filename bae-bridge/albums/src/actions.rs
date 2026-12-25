//! Album and release operations the apps call.

use crate::{BridgeAlbums, BridgeSortCriterion};
#[cfg(desktop)]
use bae_bridge_shared::BridgeCoverSelection;
use bae_bridge_shared::{BridgeAlbum, BridgeError};

forward! { BridgeAlbums: save this => {
    fn set_primary_release(album_id: String, release_id: String) -> () {
        this.library
            .records()
            .set_album_primary_release(&album_id, &release_id)
            .await
            .map_err(bae_app_base::LibraryError::from)
            .map_err(BridgeError::from)
    }

    fn delete_album(album_id: String) -> () {
        Ok(this.library.records().delete_requested_album(&album_id).await.map_err(bae_app_base::LibraryError::from)?)
    }

    /// True when the release's album went with it.
    fn delete_release(release_id: String) -> bool {
        Ok(this.library.records().delete_requested_release(&release_id).await.map_err(bae_app_base::LibraryError::from)?)
    }

} }

forward! { BridgeAlbums: read this => {
    /// One track of a release as a browse item shows it, read once; `None`
    /// when the release has no such track.
    fn read_release_track(
        release_id: String,
        track_id: String,
    ) -> Option<crate::types::BridgeListedTrack> {
        this.services
            .find_release_track(&release_id, &track_id)
            .await
            .map_err(BridgeError::from)
    }

    /// One album as a browse item shows it, read once; `None` when the album
    /// grid doesn't list it.
    fn read_album_item(album_id: String) -> Option<BridgeAlbum> {
        this.services.find_album_item(&album_id).await.map_err(BridgeError::from)
    }

    /// One composer as a browse item shows it, read once; `None` when the
    /// composer list doesn't show it.
    fn read_composer_item(person_id: String) -> Option<crate::types::BridgeComposerSummary> {
        this.services.find_composer_item(&person_id).await.map_err(BridgeError::from)
    }

    /// The albums of the grid's cards from the card of `from_album_id` to the
    /// card of `to_album_id`, both included, each album once, in the grid's
    /// order under `sort_criteria` and `group_by_artist`: what a shift-click
    /// on the grid selects. Each card is its album's card in the group of the
    /// artist its section id names when that group holds one, else the
    /// album's first card. With no card of the first album, the albums are
    /// the second's alone.
    fn album_ids_between(
        sort_criteria: Vec<BridgeSortCriterion>,
        group_by_artist: bool,
        from_album_id: String,
        from_section_id: Option<String>,
        to_album_id: String,
        to_section_id: Option<String>,
    ) -> Vec<String> {
        let from = crate::reads::album_grid::AlbumCard {
            album_id: &from_album_id,
            section_id: from_section_id.as_deref(),
        };
        let to = crate::reads::album_grid::AlbumCard {
            album_id: &to_album_id,
            section_id: to_section_id.as_deref(),
        };
        this.services
            .album_ids_between(&sort_criteria, group_by_artist, from, to)
            .await
            .map_err(BridgeError::from)
    }

    /// The primary release of each album of `album_ids` the grid lists, each
    /// album once, in the grid's order under `sort_criteria` and
    /// `group_by_artist`: what playing the grid's selection plays.
    fn release_ids_in_browse_order(
        sort_criteria: Vec<BridgeSortCriterion>,
        album_ids: Vec<String>,
        group_by_artist: bool,
    ) -> Vec<String> {
        this.services
            .release_ids_in_browse_order(&sort_criteria, album_ids, group_by_artist)
            .await
            .map_err(BridgeError::from)
    }

} }

forward! {
    #[cfg(desktop)]
    BridgeAlbums: save this => {
        /// Change the cover art for an album's release: a library image, one of
        /// the release's embedded pictures, or a remote cover fetched and stored.
        fn change_cover(release_id: String, selection: BridgeCoverSelection) -> () {
            use bae_app_base::CoverSelection;

            let core_selection = match selection {
                BridgeCoverSelection::ReleaseImage { file_id } => {
                    CoverSelection::ReleaseImage { file_id }
                }
                // The library stores the original; its copies are for drawing.
                BridgeCoverSelection::RemoteCover { selection } => CoverSelection::RemoteCover {
                    url: selection.image.url,
                    catalog: selection.source.into_core(),
                },
                BridgeCoverSelection::EmbeddedCover { hash } => CoverSelection::Embedded { hash },
            };

            this.library
                .manager()
                .change_cover(&release_id, core_selection)
                .await
                .map_err(BridgeError::from)
        }

    }
}

forward! {
    #[cfg(desktop)]
    BridgeAlbums: read this => {
        /// The text of a library release's document (a log, a text file, a
        /// track sheet) named by its release file id, decoded from the
        /// encoding it was written in.
        fn read_release_document(release_id: String, file_id: String) -> String {
            Ok(this.library.manager().read_release_document(&release_id, &file_id).await?)
        }

    }
}
