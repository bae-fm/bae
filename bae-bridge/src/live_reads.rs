//! The live reads the screens pull: each read follows one of the library's
//! views or tables through one live query of the library's, resolves what it
//! reads into the shape a screen shows, and moves to another id or window in
//! place. The library closing ends every one.

mod album_selection;
mod detail;
mod detail_snapshot;
#[cfg(desktop)]
mod import_candidate;
#[cfg(desktop)]
mod release_files;
mod release_gallery;
#[cfg(desktop)]
mod storage_inspector;

pub use album_selection::{AlbumSelectionSnapshot, LiveAlbumSelection};
pub use detail::*;
pub use detail_snapshot::{DetailSnapshot, LiveDetail};
#[cfg(desktop)]
pub use import_candidate::LiveImportCandidate;

/// One of the import pane's reads of a candidate's draft, read live by key.
/// The pane's head of the same candidate is [`LiveImportCandidate`].
#[cfg(desktop)]
pub type LiveImportCandidatePart<Value> =
    crate::live_reads::LiveDetail<Value, bae_import::CandidateKey, bae_import::ImportError>;
/// The head of a folder that failed validation, read live by key.
#[cfg(desktop)]
pub type LiveInvalidCandidateHead = LiveImportCandidatePart<bae_import::triage::InvalidRow>;
/// The files of a folder that failed validation that are no images, read live
/// by key.
#[cfg(desktop)]
pub type LiveInvalidCandidateFiles = LiveImportCandidatePart<Vec<bae_import::MappingFile>>;
/// The summary of a candidate's draft, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateSummary = LiveImportCandidatePart<bae_import::CandidateDraftSummary>;
/// The album artists of a candidate's draft, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateAlbumArtists = LiveImportCandidatePart<bae_import::ArtistField>;
/// The track table of a candidate's draft, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateTracks = LiveImportCandidatePart<Vec<bae_import::TrackTableSide>>;
/// The files that no track of a candidate's draft plays from, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateFiles = LiveImportCandidatePart<Vec<bae_import::MappingFileRow>>;
/// The images of a candidate's folder, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateImages = LiveImportCandidatePart<Vec<bae_import::MappingImage>>;
/// The album an import of a candidate's draft files under, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateFiledAlbum = LiveImportCandidatePart<bae_import::DraftAlbum>;
/// The audio an import of a candidate's draft leaves out, read live by key.
#[cfg(desktop)]
pub type LiveImportCandidateLeftOut = LiveImportCandidatePart<bae_import::LeftOutAudio>;
#[cfg(desktop)]
pub use release_files::*;
pub use release_gallery::*;
#[cfg(desktop)]
pub use storage_inspector::*;

use bae_app_base::LibraryManager;
use bae_store::live_query::LiveRead;
use bae_views::LibraryViews;

/// A live read that follows the request set on it: `query` starts with no
/// request, a new request points it at that, and each value it reads becomes
/// a snapshot of the request it was read for.
pub(crate) fn follow_request<Request, Projection, Snapshot>(
    library: &LibraryManager,
    query: coven::ReconfigurableLiveQuery<Option<Request>, Projection, bae_store::DbError>,
    snapshot: impl Fn(&Option<Request>, Projection) -> Snapshot + Send + 'static,
) -> LiveRead<Option<Request>, Snapshot>
where
    Projection: Clone + PartialEq + Send + 'static,
    Snapshot: Send + 'static,
    Request: Clone + PartialEq + Send + Sync + 'static,
{
    LiveRead::new(library.until_closed(query), move |read, projection| {
        Some(snapshot(read.request, projection))
    })
}

/// A live read of the rows of the selected releases the Storage Manager list
/// holds. The selection changes in place through [`LiveRead::set`].
pub type LiveStorageSelection =
    LiveRead<std::collections::BTreeSet<String>, crate::screens::BridgeStorageSelection>;

/// A live read of an import list's selected rows: what they hold and which
/// actions the person can take on them. The surface changes the selected keys
/// in place through [`LiveRead::set`].
#[cfg(desktop)]
pub type LiveImportSelection = LiveRead<
    std::collections::BTreeSet<bae_import::CandidateKey>,
    bae_import::selection::SelectionSummary,
>;

/// A live read of the covers an import candidate's picker shows, each with
/// the request it answers. The request changes in place through
/// [`LiveRead::set`]; `None` reads nothing and delivers nothing.
#[cfg(desktop)]
pub type LiveCoverGallery =
    LiveRead<Option<bae_import::CoverGalleryRequest>, bae_import::CoverGallerySnapshot>;

/// A live read of where each watched folder's scan stands, with an alert for
/// each problem not among the alerts the app raised. The raised alerts change
/// in place through [`LiveRead::set`].
#[cfg(desktop)]
pub type LiveFolderScans = LiveRead<bae_import::RaisedScanAlerts, bae_import::FolderScanProgress>;

/// A live read of the images the lightbox of a candidate's folder shows.
/// The candidate and the image shown change in place through
/// [`LiveRead::set`]; `None` reads nothing.
#[cfg(desktop)]
pub type LiveFolderImages =
    LiveRead<Option<bae_import::FolderImagesRequest>, bae_import::FolderImagesSnapshot>;

/// A live read of one release's files in one order. The release and order
/// change in place through
/// [`LiveRead::set`]; `None` reads
/// nothing.
#[cfg(desktop)]
pub type LiveReleaseFiles = LiveRead<
    Option<crate::types::BridgeReleaseFilesRequest>,
    crate::types::BridgeReleaseFilesSnapshot,
>;

/// A live read of a release's gallery: the pictures of its files, its embedded
/// pictures and its catalogs, each with the request it answers. The request
/// changes in place through [`LiveRead::set`]; `None` reads nothing.
pub type LiveReleaseGallery = LiveRead<
    Option<crate::types::BridgeReleaseGalleryRequest>,
    crate::types::BridgeReleaseGallerySnapshot,
>;
