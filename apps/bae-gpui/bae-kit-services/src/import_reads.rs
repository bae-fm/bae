use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateDraftSummary, BridgeCandidateImages, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeDraftAlbum, BridgeError, BridgeImport,
    BridgeImportCandidateHead, BridgeInvalidCandidate, BridgeInvalidCandidateFiles,
    BridgeLeftOutAudio,
};

use crate::KeyedDetailQuery;

macro_rules! candidate_reads {
    ($name:ident { $($read:ident: $value:ty),+ $(,)? }) => {
        pub trait $name {
            $(fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError>;)+
        }

        impl $name for BridgeImport {
            $(
                fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError> {
                    crate::people_reads::detail!(BridgeImport::$read(self), id)
                }
            )+
        }
    };
}

candidate_reads! {
    ImportCandidateReads {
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
    InvalidCandidateReads {
        subscribe_invalid_candidate_head: BridgeInvalidCandidate,
        subscribe_invalid_candidate_files: BridgeInvalidCandidateFiles,
        subscribe_invalid_candidate_images: BridgeCandidateImages,
    }
}
