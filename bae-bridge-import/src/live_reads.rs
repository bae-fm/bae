//! The import screens' live reads: each follows one of the library's views or
//! tables through one live query and moves to another key or request in place.
//! The library closing ends every one.

use bae_store::live_query::LiveRead;

mod import_candidate;

pub use import_candidate::LiveImportCandidate;

/// One of the import pane's reads of a candidate's draft, read live by key.
/// The pane's head of the same candidate is [`LiveImportCandidate`].
pub type LiveImportCandidatePart<Value> = bae_bridge_shared::live_reads::LiveDetail<
    Value,
    bae_import::CandidateKey,
    bae_import::ImportError,
>;
/// The head of a folder that failed validation, read live by key.
pub type LiveInvalidCandidateHead = LiveImportCandidatePart<bae_import::triage::InvalidRow>;
/// The files of a folder that failed validation that are no images, read live
/// by key.
pub type LiveInvalidCandidateFiles = LiveImportCandidatePart<Vec<bae_import::MappingFile>>;
/// The summary of a candidate's draft, read live by key.
pub type LiveImportCandidateSummary = LiveImportCandidatePart<bae_import::CandidateDraftSummary>;
/// The album artists of a candidate's draft, read live by key.
pub type LiveImportCandidateAlbumArtists = LiveImportCandidatePart<bae_import::ArtistField>;
/// The track table of a candidate's draft, read live by key.
pub type LiveImportCandidateTracks = LiveImportCandidatePart<Vec<bae_import::TrackTableSide>>;
/// The files that no track of a candidate's draft plays from, read live by key.
pub type LiveImportCandidateFiles = LiveImportCandidatePart<Vec<bae_import::MappingFileRow>>;
/// The images of a candidate's folder, read live by key.
pub type LiveImportCandidateImages = LiveImportCandidatePart<Vec<bae_import::MappingImage>>;
/// The album an import of a candidate's draft files under, read live by key.
pub type LiveImportCandidateFiledAlbum = LiveImportCandidatePart<bae_import::DraftAlbum>;
/// The audio an import of a candidate's draft leaves out, read live by key.
pub type LiveImportCandidateLeftOut = LiveImportCandidatePart<bae_import::LeftOutAudio>;
/// A live read of an import list's selected rows: what they hold and which
/// actions the person can take on them. The surface changes the selected keys
/// in place through [`LiveRead::set`].
pub type LiveImportSelection = LiveRead<
    std::collections::BTreeSet<bae_import::CandidateKey>,
    bae_import::selection::SelectionSummary,
>;

/// A live read of the covers an import candidate's picker shows, each with
/// the request it answers. The request changes in place through
/// [`LiveRead::set`]; `None` reads nothing and delivers nothing.
pub type LiveCoverGallery = LiveRead<
    Option<crate::types::BridgeCoverGalleryRequest>,
    crate::types::BridgeCoverGallerySnapshot,
>;

/// A live read of where each watched folder's scan stands, with an alert for
/// each problem not among the alerts the app raised. The raised alerts change
/// in place through [`LiveRead::set`].
pub type LiveFolderScans =
    LiveRead<crate::reads::folder_scans::RaisedScanAlerts, crate::types::BridgeFolderScans>;

/// A live read of the images the lightbox of a candidate's folder shows.
/// The candidate and the image shown change in place through
/// [`LiveRead::set`]; `None` reads nothing.
pub type LiveFolderImages = LiveRead<
    Option<crate::types::BridgeFolderImagesRequest>,
    crate::types::BridgeFolderImagesSnapshot,
>;
