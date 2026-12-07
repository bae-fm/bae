//! The live reads of the parts of a library release's editor on
//! [`AppServices`], each set to the form the editor holds.

use super::*;

impl AppServices {
    delegate_sync!(release_editor, subscribe_release_edit_head => subscribe_release_edit_head() -> bae_import::LiveReleaseEditPart<Option<bae_import::ReleaseEditHead>>);
    delegate_sync!(release_editor, subscribe_release_edit_album_artists => subscribe_release_edit_album_artists() -> bae_import::LiveReleaseEditPart<Option<bae_import::ArtistField>>);
    delegate_sync!(release_editor, subscribe_release_edit_tracks => subscribe_release_edit_tracks() -> bae_import::LiveReleaseEditPart<Option<Vec<bae_import::TrackTableSide>>>);
    delegate_sync!(release_editor, subscribe_release_edit_files => subscribe_release_edit_files() -> bae_import::LiveReleaseEditPart<Option<Vec<bae_import::MappingFileRow>>>);
    delegate_sync!(release_editor, subscribe_release_edit_images => subscribe_release_edit_images() -> bae_import::LiveReleaseEditPart<Option<Vec<bae_import::ReleaseImage>>>);
    delegate_sync!(release_editor, subscribe_release_edit_filed_album => subscribe_release_edit_filed_album() -> bae_import::LiveReleaseEditPart<Option<bae_import::DraftAlbum>>);
    delegate_sync!(release_editor, subscribe_release_edit_files_to_read => subscribe_release_edit_files_to_read() -> bae_import::LiveReleaseEditPart<Option<Vec<String>>>);
}
