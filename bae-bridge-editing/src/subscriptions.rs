//! The calls that open the live reads of a release editor's parts.

use std::sync::Arc;

use crate::{screens, BridgeEditing};

#[uniffi::export]
impl BridgeEditing {
    /// A release editor's head, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_head(&self) -> Arc<crate::ReleaseEditHeadSubscription> {
        screens::release_edit_head(
            self.library.release_editor().subscribe_release_edit_head(),
            self.runtime.clone(),
        )
    }

    /// A release editor's album artists, showing nothing until `set_form`
    /// names the form the editor holds.
    pub fn subscribe_release_edit_album_artists(
        &self,
    ) -> Arc<crate::ReleaseEditAlbumArtistsSubscription> {
        screens::release_edit_album_artists(
            self.library.release_editor().subscribe_release_edit_album_artists(),
            self.runtime.clone(),
        )
    }

    /// A release editor's tracks, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_tracks(&self) -> Arc<crate::ReleaseEditTracksSubscription> {
        screens::release_edit_tracks(
            self.library.release_editor().subscribe_release_edit_tracks(),
            self.runtime.clone(),
        )
    }

    /// A release editor's files no track plays from, showing nothing until
    /// `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_files(&self) -> Arc<crate::ReleaseEditFilesSubscription> {
        screens::release_edit_files(
            self.library.release_editor().subscribe_release_edit_files(),
            self.runtime.clone(),
        )
    }

    /// A release editor's images, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_images(&self) -> Arc<crate::ReleaseEditImagesSubscription> {
        screens::release_edit_images(
            self.library.release_editor().subscribe_release_edit_images(),
            self.runtime.clone(),
        )
    }

    /// The album a release editor's save files the release under, showing
    /// nothing until `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_filed_album(
        &self,
    ) -> Arc<crate::ReleaseEditFiledAlbumSubscription> {
        screens::release_edit_filed_album(
            self.library.release_editor().subscribe_release_edit_filed_album(),
            self.runtime.clone(),
        )
    }

    /// The audio files a release editor's save reads first, showing nothing
    /// until `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_files_to_read(
        &self,
    ) -> Arc<crate::ReleaseEditFilesToReadSubscription> {
        screens::release_edit_files_to_read(
            self.library.release_editor().subscribe_release_edit_files_to_read(),
            self.runtime.clone(),
        )
    }
}
