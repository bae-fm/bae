//! bae's library records and where each release's files are: artists, albums,
//! releases, tracks, works and labels with their files, the rules that resolve
//! credits and labels and merge identities, the row writers an import and an
//! edit call inside their own writes, release storage, and the language this
//! device orders names in, behind the `Records` owner.

mod cache_limit;
pub mod credits;
pub mod identity;
mod models;
pub mod records;
pub mod release_cover_lists;
pub use release_cover_lists::ReleaseCoverLists;
mod release_file_role;
pub mod release_storage;
mod resolved_track_audio;
pub mod source_audio;
pub mod stated_format;
pub mod stored_name;
pub mod synced;
pub mod unavailable_originals;
mod upload_progress;

#[cfg(any(test, feature = "test-utils"))]
pub mod test_fixtures;

pub use cache_limit::CacheLimit;
pub use models::*;
#[cfg(any(test, feature = "test-utils"))]
pub use records::{credit_people_checked_on, resolved_in_an_empty_library};
pub use records::{TrackList, TrackReading};
pub use release_file_role::{DocumentKind, ReleaseFileRole};
// Only an import names its own artist credits from outside bae-records.
pub use records::catalog_covers::CatalogCoverError;
pub use records::lacked_downloads::{LackedFailure, LackedPage, LackedPageLookedAt};
pub use records::name_sort::SortLanguageError;
pub use records::person_catalog_link::{linked_records, LinkedRecord};
pub use records::person_download_activity::PersonDownloadWait;
pub use records::person_downloads::{
    DownloadSessionError, DownloadSources, OpenPersonPage, PersonDownloads, ReleaseLookedAt,
};
pub use records::person_edit::{
    person_links, BioEdit, LanguageText, LanguageTextEdit, LinksEdit, NameChange, NameEdit,
    PersonBio, PersonEdit, PersonSource, PersonText,
};
pub use records::person_edits::{merge_survivor, KeptName, PersonEditError, PersonEditRefusal};
pub use records::track_display::TrackDisplay;
pub use records::AlbumFields;
#[cfg(desktop)]
pub use records::RecordsChange;
pub use records::ReleaseMetadataRows;
pub use records::ReleaseOriginal;
pub use records::{DbTrackTags, ReleaseWithFiles, TrackForSave, TrackSaveRead, UnknownTrack};
pub use records::{
    Deleted, DeletionError, DeletionRefusal, EmbeddedPictureFileRefs, IdentityRefusal,
    IdentityWriteError, ImageReadError, ImageWriteError, ImageWriteRefusal, KeptImageError,
    PressingParts, PrimaryReleaseError, Records, ReleaseDeletion, RequestedDeletionError,
};
#[cfg(desktop)]
pub use records::{GonePicked, PersonCredits};
#[cfg(desktop)]
pub use records::{
    GonePicks, ReleaseEditPlan, ReleaseEditRefusal, ReleaseEditSaveError, ReleaseEditWrite,
};
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use records::{SeededAlbum, SeededAudio, SeededPicture, SeededRelease, SeededWorks};
pub use resolved_track_audio::TrackAudioError;
#[cfg(desktop)]
pub use unavailable_originals::UnavailableOriginalRows;
pub use unavailable_originals::UnavailableOriginals;
pub use upload_progress::{UploadActivity, UploadProgress, UploadStep};

include!(concat!(env!("OUT_DIR"), "/schema.rs"));
