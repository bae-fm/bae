use std::{
    cell::RefCell,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateCards, BridgeCandidateDraftSummary, BridgeCandidateImages,
    BridgeCandidateRuntimeSnapshot, BridgeCandidateTracks, BridgeCandidateUnplayedFiles,
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeDraftAlbum, BridgeError,
    BridgeFolderImagesSnapshot, BridgeImportCandidateHead, BridgeInvalidCandidate,
    BridgeInvalidCandidateFiles, BridgeLeftOutAudio, BridgeSearchCards, BridgeSearchHead,
    BridgeSearchSources,
};
use bae_gpui_bae_kit_services::{
    CandidateIdentifyReads, FolderImagesQuery, ImportCandidateQueries, ImportPictureReads,
    InvalidCandidateQueries, KeyedDetailQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeDetailAnswers, OwedAnswers, PullQueue, RecordedCall};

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
    FakeImportCandidateQueries, ImportCandidateQueries {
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
    FakeInvalidCandidateQueries, InvalidCandidateQueries {
        head, subscribe_invalid_candidate_head => BridgeInvalidCandidate,
        files, subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles,
        images, subscribe_invalid_candidate_images => BridgeCandidateImages,
    }
}

/// The newest read of one identification value, which the test owes.
type Newest<V> = RefCell<Weak<PullQueue<V>>>;

macro_rules! identify_reads {
    ($($field:ident, $owe:ident, $read:ident => $value:ty),+ $(,)?) => {
        /// The reads of a candidate's identification and typed search. A test owes each value.
        #[derive(Default)]
        pub struct FakeCandidateSearch {
            line: OwedAnswers,
            $($field: Newest<$value>,)+
        }

        impl FakeCandidateSearch {
            pub fn new(line: OwedAnswers) -> Self {
                Self { line, ..Self::default() }
            }

            $(
                pub fn $owe(&self, value: $value) {
                    answer_newest(&self.$field, Ok(value));
                }
            )+
        }

        impl CandidateIdentifyReads for FakeCandidateSearch {
            $(
                fn $read(&self, key: Vec<u8>) -> Arc<PulledValues<$value>> {
                    follow(&self.$field, &self.line, stringify!($read), &format!("{key:?}"))
                }
            )+
        }
    };
}

identify_reads! {
    runtime, owe_runtime, candidate_runtime => BridgeCandidateRuntimeSnapshot,
    cards, owe_cards, candidate_cards => BridgeCandidateCards,
    head, owe_search_head, candidate_search_head => BridgeSearchHead,
    sources, owe_search_sources, candidate_search_sources => BridgeSearchSources,
    search_cards, owe_search_cards, candidate_search_cards => BridgeSearchCards,
}

impl FakeCandidateSearch {
    pub fn fail_runtime(&self, error: BridgeError) {
        answer_newest(&self.runtime, Err(error));
    }

    pub fn fail_cards(&self, error: BridgeError) {
        answer_newest(&self.cards, Err(error));
    }

    pub fn fail_search_cards(&self, error: BridgeError) {
        answer_newest(&self.search_cards, Err(error));
    }
}

fn answer_newest<V: Send + 'static>(newest: &Newest<V>, answer: Result<V, BridgeError>) {
    newest.borrow().upgrade().expect("the value is read").owe(answer);
}

fn follow<V: Send + 'static>(
    newest: &Newest<V>,
    line: &OwedAnswers,
    name: &str,
    arguments: &str,
) -> Arc<PulledValues<V>> {
    let source = PullQueue::with_arguments(line, name, arguments);
    newest.replace(Arc::downgrade(&source));
    PulledValues::map(source, std::convert::identity)
}

/// The reads of a candidate's pictures. A test owes each folder's images and each gallery.
#[derive(Default)]
pub struct FakeImportPictures {
    line: OwedAnswers,
    images: Newest<BridgeFolderImagesSnapshot>,
    pub galleries: FakeDetailAnswers<BridgeCoverGalleryRequest, BridgeCoverGallery>,
}

impl FakeImportPictures {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, ..Self::default() }
    }

    pub fn owe_folder_images(&self, snapshot: BridgeFolderImagesSnapshot) {
        self.images.borrow().upgrade().expect("the images are read").owe(Ok(snapshot));
    }
}

impl ImportPictureReads for FakeImportPictures {
    fn folder_images(&self) -> FolderImagesQuery {
        let line = self.line.clone();
        FolderImagesQuery {
            set_request: Box::new(move |request| {
                line.record(&RecordedCall::new(
                    "folder_images.set_request",
                    &format!("{request:?}"),
                ))
            }),
            values: follow(&self.images, &self.line, "subscribe_folder_images", ""),
        }
    }

    fn cover_gallery(
        &self,
        request: BridgeCoverGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeCoverGalleryRequest, BridgeCoverGallery>, BridgeError> {
        self.galleries.open(&self.line, "subscribe_cover_gallery", request)
    }
}
