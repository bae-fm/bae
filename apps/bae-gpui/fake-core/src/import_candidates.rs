use std::{
    cell::RefCell,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCandidateCards, BridgeCandidateDraftSummary, BridgeCandidateImages,
    BridgeCandidateRuntimeSnapshot, BridgeCandidateTracks, BridgeCandidateUnplayedFiles,
    BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeDraftAlbum, BridgeError,
    BridgeFolderImages, BridgeFolderImagesSnapshot, BridgeImportCandidateHead,
    BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeLeftOutAudio, BridgeSearchCards,
    BridgeSearchHead, BridgeSearchSources, BridgeSheetLineId, BridgeSheetLineOptions,
};
use bae_gpui_bae_kit_services::{
    CandidateIdentifyReads, FolderImagesQuery, ImportCandidateQueries, ImportPictureReads,
    InvalidCandidateQueries, KeyedDetailQuery, SheetLineQueries,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeDetailAnswers, OwedAnswers, PullQueue, RecordedCall};

/// The folders whose reads the fake core answers at once. A read of any other folder is owed
/// by the test.
#[derive(Default)]
pub struct FakeCandidates {
    pub found: Vec<FakeCandidate>,
    pub invalid: Vec<FakeInvalidFolder>,
}

/// One found folder as each of its reads answers it.
pub struct FakeCandidate {
    pub head: BridgeImportCandidateHead,
    /// What the reads of the folder's draft answer; `None` for a folder that holds no draft,
    /// as an imported one holds none.
    pub draft: Option<FakeDraft>,
    pub images: Option<BridgeCandidateImages>,
    /// What Find online reads of the folder, for one whose pane opens on it.
    pub identify: Option<FakeIdentify>,
    /// What the lightbox over the folder's images shows.
    pub lightbox: Option<BridgeFolderImages>,
}

/// What the reads of a folder's draft answer, each `None` where core's read answers with none.
pub struct FakeDraft {
    pub summary: BridgeCandidateDraftSummary,
    pub album_artists: Option<BridgeArtistField>,
    pub tracks: BridgeCandidateTracks,
    pub files: Option<BridgeCandidateUnplayedFiles>,
    pub filed_album: Option<BridgeDraftAlbum>,
    pub left_out: Option<BridgeLeftOutAudio>,
}

/// What the reads of a folder's identification and typed search answer.
pub struct FakeIdentify {
    pub runtime: BridgeCandidateRuntimeSnapshot,
    pub cards: BridgeCandidateCards,
    pub head: BridgeSearchHead,
    pub sources: BridgeSearchSources,
    pub search_cards: BridgeSearchCards,
}

/// A folder that failed the scan's checks, as each of its reads answers it.
pub struct FakeInvalidFolder {
    pub head: BridgeInvalidCandidate,
    pub files: BridgeInvalidCandidateFiles,
    pub images: BridgeCandidateImages,
}

impl FakeCandidates {
    fn found(&self, key: &[u8]) -> Option<&FakeCandidate> {
        self.found.iter().find(|folder| folder.head.candidate.candidate_key == key)
    }

    fn invalid(&self, key: &[u8]) -> Option<&FakeInvalidFolder> {
        self.invalid.iter().find(|folder| folder.head.candidate_key == key)
    }

    fn identify(&self, key: &[u8]) -> Option<&FakeIdentify> {
        self.found(key)?.identify.as_ref()
    }
}

macro_rules! candidate_reads {
    ($name:ident, $reads:ident, $folder:ident $(, $lines:ident)? {
        $($field:ident, $read:ident => $value:ty = $known:expr),+ $(,)?
    }) => {
        #[derive(Default)]
        pub struct $name {
            line: OwedAnswers,
            known: Arc<FakeCandidates>,
            $(
                /// The choices of the FILE lines of CUE sheets, which a test answers.
                pub $lines: FakeDetailAnswers<BridgeSheetLineId, BridgeSheetLineOptions>,
            )?
            $(pub $field: FakeDetailAnswers<Vec<u8>, $value>,)+
        }

        impl $name {
            pub fn new(line: OwedAnswers) -> Self {
                Self { line, ..Self::default() }
            }

            /// [`Self::new`], answering at once the reads of the folders `known` has.
            pub fn knowing(line: OwedAnswers, known: Arc<FakeCandidates>) -> Self {
                Self { line, known, ..Self::default() }
            }
        }

        impl $reads for $name {
            $(
                fn $read(&self, id: Vec<u8>) -> Result<KeyedDetailQuery<Vec<u8>, $value>, BridgeError> {
                    let known = self.known.clone();
                    let answer: fn(&_) -> Option<$value> = $known;
                    self.$field.open_known(&self.line, stringify!($read), id, move |id| {
                        known.$folder(id).map(answer)
                    })
                }
            )+
        }
    };
}

candidate_reads! {
    FakeImportCandidateQueries, ImportCandidateQueries, found, sheet_lines {
        head, subscribe_import_candidate_head => BridgeImportCandidateHead =
            |folder: &FakeCandidate| Some(folder.head.clone()),
        summary, subscribe_import_candidate_summary => BridgeCandidateDraftSummary =
            |folder: &FakeCandidate| folder.draft.as_ref().map(|draft| draft.summary.clone()),
        album_artists, subscribe_import_candidate_album_artists => BridgeArtistField =
            |folder: &FakeCandidate| folder.draft.as_ref()?.album_artists.clone(),
        tracks, subscribe_import_candidate_tracks => BridgeCandidateTracks =
            |folder: &FakeCandidate| folder.draft.as_ref().map(|draft| draft.tracks.clone()),
        files, subscribe_import_candidate_files => BridgeCandidateUnplayedFiles =
            |folder: &FakeCandidate| folder.draft.as_ref()?.files.clone(),
        images, subscribe_import_candidate_images => BridgeCandidateImages =
            |folder: &FakeCandidate| folder.images.clone(),
        filed_album, subscribe_import_candidate_filed_album => BridgeDraftAlbum =
            |folder: &FakeCandidate| folder.draft.as_ref()?.filed_album.clone(),
        left_out, subscribe_import_candidate_left_out => BridgeLeftOutAudio =
            |folder: &FakeCandidate| folder.draft.as_ref()?.left_out.clone(),
    }
}

impl SheetLineQueries for FakeImportCandidateQueries {
    fn sheet_line_choices(
        &self,
        id: BridgeSheetLineId,
    ) -> Result<KeyedDetailQuery<BridgeSheetLineId, BridgeSheetLineOptions>, BridgeError> {
        self.sheet_lines.open(&self.line, "subscribe_sheet_line_choices", id)
    }
}

candidate_reads! {
    FakeInvalidCandidateQueries, InvalidCandidateQueries, invalid {
        head, subscribe_invalid_candidate_head => BridgeInvalidCandidate =
            |folder: &FakeInvalidFolder| Some(folder.head.clone()),
        files, subscribe_invalid_candidate_files => BridgeInvalidCandidateFiles =
            |folder: &FakeInvalidFolder| Some(folder.files.clone()),
        images, subscribe_invalid_candidate_images => BridgeCandidateImages =
            |folder: &FakeInvalidFolder| Some(folder.images.clone()),
    }
}

/// The newest read of one identification value, which the test owes.
type Newest<V> = RefCell<Weak<PullQueue<V>>>;

macro_rules! identify_reads {
    ($($field:ident, $owe:ident, $read:ident => $value:ty = $known:ident),+ $(,)?) => {
        /// The reads of a candidate's identification and typed search. A test owes each value of
        /// a folder that the fixture does not know.
        #[derive(Default)]
        pub struct FakeCandidateSearch {
            line: OwedAnswers,
            known: Arc<FakeCandidates>,
            $($field: Newest<$value>,)+
        }

        impl FakeCandidateSearch {
            pub fn new(line: OwedAnswers) -> Self {
                Self { line, ..Self::default() }
            }

            /// [`Self::new`], answering at once the reads of the folders `known` has.
            pub fn knowing(line: OwedAnswers, known: Arc<FakeCandidates>) -> Self {
                Self { line, known, ..Self::default() }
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
                    let source =
                        follow(&self.$field, &self.line, stringify!($read), &format!("{key:?}"));
                    if let Some(identify) = self.known.identify(&key) {
                        source.owe(Ok(identify.$known.clone()));
                    }
                    PulledValues::map(source, std::convert::identity)
                }
            )+
        }
    };
}

identify_reads! {
    runtime, owe_runtime, candidate_runtime => BridgeCandidateRuntimeSnapshot = runtime,
    cards, owe_cards, candidate_cards => BridgeCandidateCards = cards,
    head, owe_search_head, candidate_search_head => BridgeSearchHead = head,
    sources, owe_search_sources, candidate_search_sources => BridgeSearchSources = sources,
    search_cards, owe_search_cards, candidate_search_cards => BridgeSearchCards = search_cards,
}

impl FakeCandidateSearch {
    pub fn fail_runtime(&self, error: BridgeError) {
        answer_newest(&self.runtime, Err(error));
    }

    pub fn fail_cards(&self, error: BridgeError) {
        answer_newest(&self.cards, Err(error));
    }

    pub fn fail_search_sources(&self, error: BridgeError) {
        answer_newest(&self.sources, Err(error));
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
) -> Arc<PullQueue<V>> {
    let source = PullQueue::with_arguments(line, name, arguments);
    newest.replace(Arc::downgrade(&source));
    source
}

/// The reads of a candidate's pictures. A test owes each gallery, and the folder images of a
/// folder that the fixture does not know.
#[derive(Default)]
pub struct FakeImportPictures {
    line: OwedAnswers,
    known: Arc<FakeCandidates>,
    images: Newest<BridgeFolderImagesSnapshot>,
    pub galleries: FakeDetailAnswers<BridgeCoverGalleryRequest, BridgeCoverGallery>,
}

impl FakeImportPictures {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, ..Self::default() }
    }

    /// [`Self::new`], answering at once the images of the folders `known` has.
    pub fn knowing(line: OwedAnswers, known: Arc<FakeCandidates>) -> Self {
        Self { line, known, ..Self::default() }
    }

    pub fn owe_folder_images(&self, snapshot: BridgeFolderImagesSnapshot) {
        answer_newest(&self.images, Ok(snapshot));
    }
}

impl ImportPictureReads for FakeImportPictures {
    fn folder_images(&self) -> FolderImagesQuery {
        let line = self.line.clone();
        let source = follow(&self.images, &self.line, "subscribe_folder_images", "");
        let (answered, known) = (source.clone(), self.known.clone());
        FolderImagesQuery {
            set_request: Box::new(move |request| {
                line.record(&RecordedCall::new(
                    "folder_images.set_request",
                    &format!("{request:?}"),
                ))?;
                let images = request
                    .as_ref()
                    .and_then(|request| known.found(&request.candidate_key))
                    .and_then(|folder| folder.lightbox.clone());
                if let Some(images) = images {
                    answered.owe(Ok(BridgeFolderImagesSnapshot { request, images: Some(images) }));
                }
                Ok(())
            }),
            values: PulledValues::map(source, std::convert::identity),
        }
    }

    fn cover_gallery(
        &self,
        request: BridgeCoverGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeCoverGalleryRequest, BridgeCoverGallery>, BridgeError> {
        self.galleries.open(&self.line, "subscribe_cover_gallery", request)
    }
}
