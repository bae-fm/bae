//! The parts of a library release's editor as the desktop apps pull them: one
//! subscription for each thing the editor shows, each set to the form the
//! editor holds.

use bae_bridge_shared::BridgeError;

/// One part of a release editor as a pulled read, with the call that sets the
/// form it reads and the call that waits until the app has what the part shows
/// of that form.
macro_rules! release_edit_part {
    (
        $(#[doc = $doc:literal])*
        $object:ident: $part:ty => $bridge:ty, converted by $convert:expr, built by $make:ident
    ) => {
        pulled_read! {
            $(#[doc = $doc])*
            $object:
                bae_import::LiveReleaseEditPart<$part> => $bridge,
            converted by $convert,
            built by $make
        }

        #[uniffi::export(async_runtime = "tokio")]
        impl $object {
            /// Read the part of `form` from now on: the form the editor holds
            /// after its last change.
            pub fn set_form(
                &self,
                form: std::sync::Arc<crate::BridgeReleaseEditForm>,
            ) -> Result<(), BridgeError> {
                self.inner
                    .set(Some(form.core().clone()))
                    .map(|_revision| ())
                    .map_err(BridgeError::from)
            }

            /// Returns once the app has taken what the part shows of the form
            /// set last, or of a newer one, and has asked for the next value.
            /// A read that failed or ended stops the wait.
            pub async fn form_delivered(
                self: std::sync::Arc<Self>,
            ) -> Result<(), BridgeError> {
                // In debug builds the call counts until it returns, as a
                // save's call does.
                let _counted = self.inner.delivery().part();
                let delivered = self.inner.request_delivered();
                let runtime = self.runtime.clone();
                runtime
                    .request_delivered(concat!(stringify!($object), ".form_delivered"), delivered)
                    .await
            }
        }
    };
}

release_edit_part! {
    /// A release editor's head: the release's cover, the summary of its audio
    /// and its records, for the form it set last; `None` once the form's
    /// release is gone.
    ReleaseEditHeadSubscription:
        Option<bae_import::ReleaseEditHead> => Option<crate::BridgeReleaseEditHead>,
    converted by |head: Option<bae_import::ReleaseEditHead>| {
        head.map(crate::BridgeReleaseEditHead::from_core)
    },
    built by release_edit_head
}

release_edit_part! {
    /// A release editor's album artists, each with how it stands to the
    /// library, for the form it set last; `None` when the form names none.
    ReleaseEditAlbumArtistsSubscription:
        Option<bae_import::ArtistField> => Option<bae_bridge_shared::BridgeArtistField>,
    converted by |field: Option<bae_import::ArtistField>| {
        field.map(bae_bridge_shared::BridgeArtistField::from_core)
    },
    built by release_edit_album_artists
}

release_edit_part! {
    /// A release editor's tracks on the track table's sides, each beside the
    /// form row that edits it, for the form it set last; `None` when the
    /// release has no track.
    ReleaseEditTracksSubscription:
        Option<Vec<bae_import::TrackTableSide>> => Option<Vec<bae_bridge_shared::BridgeTrackTableSide>>,
    converted by |sides: Option<Vec<bae_import::TrackTableSide>>| {
        sides.map(|sides| {
            sides.into_iter().map(bae_bridge_shared::BridgeTrackTableSide::from_core).collect()
        })
    },
    built by release_edit_tracks
}

release_edit_part! {
    /// The files a release editor shows under the tracks: the files no track
    /// plays from, in the release's file order, headed by each CUE sheet the
    /// form ignores or leaves with no audio, for the form it set last; `None`
    /// when the release carries none.
    ReleaseEditFilesSubscription:
        Option<Vec<bae_import::MappingFileRow>> => Option<Vec<bae_bridge_shared::BridgeMappingFileRow>>,
    converted by |files: Option<Vec<bae_import::MappingFileRow>>| {
        files.map(|files| {
            files.into_iter().map(bae_bridge_shared::BridgeMappingFileRow::from_core).collect()
        })
    },
    built by release_edit_files
}

release_edit_part! {
    /// The images bae can show among a release editor's release's files, in
    /// the release's file order; `None` when it has none.
    ReleaseEditImagesSubscription:
        Option<Vec<bae_import::ReleaseImage>> => Option<Vec<crate::BridgeReleaseImage>>,
    converted by |images: Option<Vec<bae_import::ReleaseImage>>| {
        images.map(|images| {
            images.into_iter().map(crate::BridgeReleaseImage::from_core).collect()
        })
    },
    built by release_edit_images
}

release_edit_part! {
    /// The album a release editor's save files the release under, for the
    /// form it set last.
    ReleaseEditFiledAlbumSubscription:
        Option<bae_import::DraftAlbum> => Option<bae_bridge_shared::BridgeDraftAlbum>,
    converted by |album: Option<bae_import::DraftAlbum>| {
        album.map(bae_bridge_shared::BridgeDraftAlbum::from_core)
    },
    built by release_edit_filed_album
}

release_edit_part! {
    /// The names of the audio files a release editor's save reads before it
    /// writes, in name order, for the form it set last; `None` while a save
    /// measures no audio (the form moves no `FILE` line onto another file and
    /// ignores no sheet); an empty list when the save measures audio and reads
    /// no new file, as when it ignores a sheet.
    ReleaseEditFilesToReadSubscription:
        Option<Vec<String>> => Option<Vec<String>>,
    converted by |names: Option<Vec<String>>| names,
    built by release_edit_files_to_read
}
