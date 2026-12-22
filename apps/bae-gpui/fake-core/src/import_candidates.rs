use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateDraftSummary, BridgeCandidateImages, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeDraftAlbum, BridgeError, BridgeImportCandidateHead,
    BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeLeftOutAudio,
};
use bae_gpui_bae_kit_services::{ImportCandidateReads, InvalidCandidateReads, KeyedDetailQuery};

use crate::{FakeDetailAnswers, OwedAnswers};

macro_rules! candidate_reads {
    ($name:ident, $reads:ident { $($field:ident, $read:ident => $value:ty),+ $(,)? }) => {
        #[derive(Default)]
        pub struct $name {
            line: OwedAnswers,
            $(pub $field: FakeDetailAnswers<Vec<u8>, $value>,)+
        }

        impl $name {
            pub fn new(line: OwedAnswers) -> Self {
                Self { line, ..Self::default() }
            }
        }

        impl $reads for $name {
            $(
                fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError> {
                    self.$field.open(&self.line, stringify!($read), id)
                }
            )+
        }
    };
}

candidate_reads! {
    FakeCandidateReads, ImportCandidateReads {
        head, subscribe_import_candidate_head => BridgeImportCandidateHead,
        summary, subscribe_import_candidate_summary => BridgeCandidateDraftSummary,
        album_artists, subscribe_import_candidate_album_artists => BridgeArtistField,
        tracks, subscribe_import_candidate_tracks => BridgeCandidateTracks,
        files, subscribe_import_candidate_files => BridgeCandidateUnplayedFiles,
        images, subscribe_import_candidate_images => BridgeCandidateImages,
        filed_album, subscribe_import_candidate_filed_album => BridgeDraftAlbum,
        left_out, subscribe_import_candidate_left_out => BridgeLeftOutAudio,
    }
}

candidate_reads! {
    FakeInvalidCandidateReads, InvalidCandidateReads {
        head, subscribe_invalid_candidate_head => BridgeInvalidCandidate,
        files, subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles,
        images, subscribe_invalid_candidate_images => BridgeCandidateImages,
    }
}
