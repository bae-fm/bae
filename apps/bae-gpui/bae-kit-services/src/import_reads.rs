use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateCards, BridgeCandidateDraftSummary, BridgeCandidateImages,
    BridgeCandidateRuntimeSnapshot, BridgeCandidateTracks, BridgeCandidateUnplayedFiles,
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverGallerySnapshot, BridgeDraftAlbum,
    BridgeError, BridgeFolderImagesRequest, BridgeFolderImagesSnapshot, BridgeImport,
    BridgeImportCandidateHead, BridgeInvalidCandidate, BridgeInvalidCandidateFiles,
    BridgeLeftOutAudio, BridgeSearchCards, BridgeSearchHead, BridgeSearchSources,
    BridgeSheetLineId, BridgeSheetLineOptions,
};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::{bridge_list_queries::values, KeyedDetailDelivery, KeyedDetailQuery};

/// The read of the audio files that a FILE line of a candidate's CUE sheet can play from.
pub trait SheetLineQueries {
    fn sheet_line_choices(
        &self,
        id: BridgeSheetLineId,
    ) -> Result<KeyedDetailQuery<BridgeSheetLineId, BridgeSheetLineOptions>, BridgeError>;
}

impl SheetLineQueries for BridgeImport {
    fn sheet_line_choices(
        &self,
        id: BridgeSheetLineId,
    ) -> Result<KeyedDetailQuery<BridgeSheetLineId, BridgeSheetLineOptions>, BridgeError> {
        crate::detail_reader::detail!(self.subscribe_sheet_line_choices(), id)
    }
}

macro_rules! candidate_reads {
    ($name:ident $(: $also:ident)? { $($read:ident: $value:ty),+ $(,)? }) => {
        pub trait $name $(: $also)? {
            $(fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError>;)+
        }

        impl $name for BridgeImport {
            $(
                fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError> {
                    crate::detail_reader::detail!(BridgeImport::$read(self), id)
                }
            )+
        }
    };
}

candidate_reads! {
    ImportCandidateQueries: SheetLineQueries {
        subscribe_import_candidate_head: BridgeImportCandidateHead,
        subscribe_import_candidate_summary: BridgeCandidateDraftSummary,
        subscribe_import_candidate_album_artists: BridgeArtistField,
        subscribe_import_candidate_tracks: BridgeCandidateTracks,
        subscribe_import_candidate_files: BridgeCandidateUnplayedFiles,
        subscribe_import_candidate_images: BridgeCandidateImages,
        subscribe_import_candidate_filed_album: BridgeDraftAlbum,
        subscribe_import_candidate_left_out: BridgeLeftOutAudio,
    }
}

candidate_reads! {
    InvalidCandidateQueries {
        subscribe_invalid_candidate_head: BridgeInvalidCandidate,
        subscribe_invalid_candidate_files: BridgeInvalidCandidateFiles,
        subscribe_invalid_candidate_images: BridgeCandidateImages,
    }
}

/// The reads of one candidate's identification and typed search, each of one key.
pub trait CandidateIdentifyReads {
    fn candidate_runtime(&self, key: Vec<u8>) -> Read<BridgeCandidateRuntimeSnapshot>;
    fn candidate_cards(&self, key: Vec<u8>) -> Read<BridgeCandidateCards>;
    fn candidate_search_head(&self, key: Vec<u8>) -> Read<BridgeSearchHead>;
    fn candidate_search_sources(&self, key: Vec<u8>) -> Read<BridgeSearchSources>;
    fn candidate_search_cards(&self, key: Vec<u8>) -> Read<BridgeSearchCards>;
}

type Read<V> = Arc<PulledValues<V>>;

impl CandidateIdentifyReads for BridgeImport {
    fn candidate_runtime(&self, key: Vec<u8>) -> Read<BridgeCandidateRuntimeSnapshot> {
        pulled!(self.subscribe_candidate_runtime(key))
    }

    fn candidate_cards(&self, key: Vec<u8>) -> Read<BridgeCandidateCards> {
        pulled!(self.subscribe_candidate_cards(key))
    }

    fn candidate_search_head(&self, key: Vec<u8>) -> Read<BridgeSearchHead> {
        pulled!(self.subscribe_candidate_search_head(key))
    }

    fn candidate_search_sources(&self, key: Vec<u8>) -> Read<BridgeSearchSources> {
        pulled!(self.subscribe_candidate_search_sources(key))
    }

    fn candidate_search_cards(&self, key: Vec<u8>) -> Read<BridgeSearchCards> {
        pulled!(self.subscribe_candidate_search_cards(key))
    }
}

impl<T: CandidateIdentifyReads> CandidateIdentifyReads for Arc<T> {
    fn candidate_runtime(&self, key: Vec<u8>) -> Read<BridgeCandidateRuntimeSnapshot> {
        T::candidate_runtime(self, key)
    }

    fn candidate_cards(&self, key: Vec<u8>) -> Read<BridgeCandidateCards> {
        T::candidate_cards(self, key)
    }

    fn candidate_search_head(&self, key: Vec<u8>) -> Read<BridgeSearchHead> {
        T::candidate_search_head(self, key)
    }

    fn candidate_search_sources(&self, key: Vec<u8>) -> Read<BridgeSearchSources> {
        T::candidate_search_sources(self, key)
    }

    fn candidate_search_cards(&self, key: Vec<u8>) -> Read<BridgeSearchCards> {
        T::candidate_search_cards(self, key)
    }
}

/// The read of the images a candidate folder's lightbox shows, whose request names the folder
/// and the image in place.
pub struct FolderImagesQuery {
    pub set_request: Box<dyn Fn(Option<BridgeFolderImagesRequest>) -> Result<(), BridgeError>>,
    pub values: Read<BridgeFolderImagesSnapshot>,
}

/// The reads of a candidate's pictures: its folder's images and its cover picker.
pub trait ImportPictureReads {
    fn folder_images(&self) -> FolderImagesQuery;
    fn cover_gallery(
        &self,
        request: BridgeCoverGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeCoverGalleryRequest, BridgeCoverGallery>, BridgeError>;
}

impl<T: ImportPictureReads> ImportPictureReads for Arc<T> {
    fn folder_images(&self) -> FolderImagesQuery {
        T::folder_images(self)
    }

    fn cover_gallery(
        &self,
        request: BridgeCoverGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeCoverGalleryRequest, BridgeCoverGallery>, BridgeError> {
        T::cover_gallery(self, request)
    }
}

impl ImportPictureReads for BridgeImport {
    fn folder_images(&self) -> FolderImagesQuery {
        let source = self.subscribe_folder_images();
        let target = source.clone();
        FolderImagesQuery {
            set_request: Box::new(move |request| target.set_request(request)),
            values: pulled!(source),
        }
    }

    fn cover_gallery(
        &self,
        request: BridgeCoverGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeCoverGalleryRequest, BridgeCoverGallery>, BridgeError> {
        let source = self.subscribe_cover_gallery();
        source.set_candidate(Some(request.candidate_key), request.focus)?;
        let target = source.clone();
        Ok(KeyedDetailQuery {
            set_id: Box::new(move |request: BridgeCoverGalleryRequest| {
                target.set_candidate(Some(request.candidate_key), request.focus)
            }),
            values: values!(source, |value: BridgeCoverGallerySnapshot| KeyedDetailDelivery {
                id: Some(value.request),
                value: Some(value.gallery)
            }),
        })
    }
}
