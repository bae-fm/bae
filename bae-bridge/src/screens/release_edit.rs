//! The parts of a library release's editor as the Mac pulls them: one
//! subscription for each thing the editor shows, each set to the form the
//! editor holds.

use crate::types::BridgeError;

/// One part of a release editor as a pulled read, with the call that sets the
/// form it reads.
macro_rules! release_edit_part {
    (
        $(#[doc = $doc:literal])*
        $object:ident: $part:ty => $bridge:ty, converted by $convert:expr, built by $make:ident
    ) => {
        pulled_read! {
            $(#[doc = $doc])*
            $object:
                bae_library::LiveReleaseEditPart<$part> => $bridge,
            converted by $convert,
            built by $make
        }

        #[uniffi::export]
        impl $object {
            /// Read the part of `form` from now on: the form the editor holds
            /// after its last change.
            #[expect(
                clippy::read_group,
                reason = "clones the form the editor holds, the person's edits, to ask the part's read with; its sheet places are no read's rows"
            )]
            pub fn set_form(
                &self,
                form: std::sync::Arc<crate::BridgeReleaseEditForm>,
            ) -> Result<(), BridgeError> {
                self.inner
                    .set(Some(form.core().clone()))
                    .map(|_revision| ())
                    .map_err(BridgeError::from)
            }
        }
    };
}

release_edit_part! {
    /// A release editor's head: the release's cover, the summary of its audio
    /// and its records, for the form it set last; `None` once the form's
    /// release is gone.
    ReleaseEditHeadSubscription:
        Option<bae_import::ReleaseEditHead> => Option<crate::types::BridgeReleaseEditHead>,
    converted by |head: Option<bae_import::ReleaseEditHead>| {
        head.map(crate::types::BridgeReleaseEditHead::from_core)
    },
    built by release_edit_head
}

release_edit_part! {
    /// A release editor's album artists, each with how it stands to the
    /// library, for the form it set last; `None` when the form names none.
    ReleaseEditAlbumArtistsSubscription:
        Option<bae_import::ArtistField> => Option<crate::types::BridgeArtistField>,
    converted by |field: Option<bae_import::ArtistField>| {
        field.map(crate::types::BridgeArtistField::from_core)
    },
    built by release_edit_album_artists
}

release_edit_part! {
    /// A release editor's tracks on the track table's sides, each beside the
    /// form row that edits it, for the form it set last; `None` when the
    /// release has no track.
    ReleaseEditTracksSubscription:
        Option<Vec<bae_import::TrackTableSide>> => Option<Vec<crate::types::BridgeTrackTableSide>>,
    converted by |sides: Option<Vec<bae_import::TrackTableSide>>| {
        sides.map(|sides| {
            sides.into_iter().map(crate::types::BridgeTrackTableSide::from_core).collect()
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
        Option<Vec<bae_import::MappingFileRow>> => Option<Vec<crate::types::BridgeMappingFileRow>>,
    converted by |files: Option<Vec<bae_import::MappingFileRow>>| {
        files.map(|files| {
            files.into_iter().map(crate::types::BridgeMappingFileRow::from_core).collect()
        })
    },
    built by release_edit_files
}

release_edit_part! {
    /// The images bae can show among a release editor's release's files, in
    /// the release's file order; `None` when it has none.
    ReleaseEditImagesSubscription:
        Option<Vec<bae_import::ReleaseImage>> => Option<Vec<crate::types::BridgeReleaseImage>>,
    converted by |images: Option<Vec<bae_import::ReleaseImage>>| {
        images.map(|images| {
            images.into_iter().map(crate::types::BridgeReleaseImage::from_core).collect()
        })
    },
    built by release_edit_images
}

release_edit_part! {
    /// The album a release editor's save files the release under, for the
    /// form it set last.
    ReleaseEditFiledAlbumSubscription:
        Option<bae_import::DraftAlbum> => Option<crate::types::BridgeDraftAlbum>,
    converted by |album: Option<bae_import::DraftAlbum>| {
        album.map(crate::types::BridgeDraftAlbum::from_core)
    },
    built by release_edit_filed_album
}

release_edit_part! {
    /// The names of the audio files a release editor's save reads before it
    /// writes, in name order, for the form it set last; `None` when it reads
    /// none.
    ReleaseEditFilesToReadSubscription:
        Option<Vec<String>> => Option<Vec<String>>,
    converted by |names: Option<Vec<String>>| names,
    built by release_edit_files_to_read
}
