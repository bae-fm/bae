use crate::credits::LibraryCredit;
use crate::models::*;
use bae_store::Store;
use bae_store::WriteContext;
use bae_store::{DbError, WriteError};
use bae_util::content_type::ContentType;
use bae_util::running_shares::{RunningShares, ShownRun};
use std::collections::{HashMap, HashSet};

mod album;
pub use album::PrimaryReleaseError;
pub(crate) mod album_identity;
mod artist_list_downloads;
pub mod artist_list_fragments;
pub(crate) mod artist_lists;
pub mod catalog_covers;
pub(crate) mod catalog_rank;
pub mod credit_rule;
pub(crate) mod lengths_disagree;
mod person;
pub mod person_catalog_link;
pub mod person_download_activity;
pub(crate) mod person_download_queue;
pub mod person_downloads;
pub mod person_edit;
pub mod person_edits;
pub(crate) mod person_fill;
pub mod person_members;
pub mod person_names;
pub mod person_pictures;
pub(crate) mod person_sql;
pub mod person_standing;
use person_names::settle_other_name;
mod catalog_match;
mod credit_candidates;
pub mod label_resolution;
pub mod person_resolution;
use label_resolution::pressing_write;
pub use label_resolution::{PressingParts, PressingWrite};
#[cfg(any(test, feature = "test-utils"))]
pub use person_resolution::{credit_people_checked_on, resolved_in_an_empty_library};
pub use person_resolution::{GonePicked, PersonCredits};
pub use person_resolution::{IdentityRefusal, IdentityWriteError};
// Only the import write resolves credits inside a release's own write.
#[cfg(desktop)]
use person_resolution::relink;
pub mod files;
pub use files::{EmbeddedPictureFileRefs, ImageWriteError, ImageWriteRefusal, ReleaseOriginal};
pub mod fragments;
pub(crate) mod identity_merges;
pub mod lacked_album_fragments;
pub mod lacked_albums;
pub mod lacked_downloads;
pub mod lacked_work_fragments;
pub mod lacked_works;
pub mod name_sort;
pub mod queued_uploads;
pub mod release_records;
pub mod spread_fragments;
mod stored_reads;
// Only identifying a release, a desktop operation, changes its records.
#[cfg(desktop)]
pub use release_records::RecordsChange;
pub mod release;
pub use release::{edited_release_of, EditedRelease, ReleaseMetadataRows};
// Only saving a release edit session writes metadata alongside records.
#[cfg(desktop)]
#[cfg(desktop)]
use release::write_release_metadata_on;
#[cfg(desktop)]
mod release_edit_save;
pub use release::AlbumFields;
#[cfg(desktop)]
pub use release_edit_save::{
    GonePicks, ReleaseEditPlan, ReleaseEditRefusal, ReleaseEditSaveError, ReleaseEditWrite,
};
mod emptied;
pub mod layout;
pub(crate) mod layout_fragments;
pub mod sheet_files;
pub mod sheet_fragments;
use emptied::Emptiable;
pub mod browse_fragments;
pub(crate) mod credit_fragments;
#[cfg(desktop)]
pub mod editor_files;
#[cfg(desktop)]
pub mod editor_tracks;
pub mod person_role_fragments;
#[cfg(desktop)]
pub use editor_tracks::draft_release_edit_row_of;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub use editor_tracks::draft_release_edit_tracks_on;
#[cfg(desktop)]
pub mod release_edit_rows;
#[cfg(desktop)]
pub use release_edit_rows::{
    editor_release_on, release_to_edit_on, EditorReleaseFacts, ReleaseToEdit,
};
pub mod details_rows;
pub mod file_fragments;
pub mod place_fragments;
mod release_deletion;
pub mod release_detail;
pub mod release_fragments;
pub(crate) mod track_group_fragments;
pub mod work_fragments;
#[cfg(desktop)]
pub use editor_files::{
    EditorFileRows, EditorFileRowsParams, EditorFileRowsRow, EditorImageRows,
    EditorImageRowsParams, EditorImageRowsRow,
};
pub mod export_numbers;
mod library_images;
#[cfg(desktop)]
mod records_filing;
pub use library_images::ImageReadError;
mod release_file;
mod release_locality;
mod release_tracks;
pub mod release_with_files;
pub mod track_display;
pub use person_pictures::KeptImageError;
pub use release_deletion::{
    Deleted, DeletionError, DeletionRefusal, ReleaseDeletion, RequestedDeletionError,
};
pub use release_tracks::{
    second_column_start, track_place_of, track_places_read, track_position_of, track_side_of,
};
pub use release_with_files::ReleaseWithFiles;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
mod seeded_albums;
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub use seeded_albums::{SeededAlbum, SeededAudio, SeededPicture, SeededRelease, SeededWorks};
#[cfg(any(test, feature = "test-utils"))]
pub(crate) mod test_capabilities;
mod track;
mod track_list;
pub use track::UnknownTrack;
pub use track_list::{TrackList, TrackReading};
pub mod track_audio;
pub mod track_fragments;
pub use track_audio::{DbTrackTags, TrackForSave, TrackSaveRead};

// Four disc names, in the natural order bae's schema names.
#[cfg(test)]
coven::read!(
    NaturallyOrderedNames { name: String },
    r#"
    SELECT listed.column1 AS name
    FROM (VALUES ('Disc 10'), ('disc 2'), ('Disc 2'), ('Disc 1')) AS listed
    ORDER BY listed.column1 COLLATE natural_order
"#
);

#[cfg(test)]
#[path = "records_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "records/covers_tests.rs"]
mod covers_tests;

#[cfg(test)]
#[path = "records/credit_sections_tests.rs"]
mod credit_sections_tests;

// A debug build's library fixture writes release files on every device.
#[cfg(any(test, feature = "test-utils", debug_assertions, desktop))]
pub mod file_writes;
pub mod image_writes;
pub mod pressing_columns;
pub mod query;
pub mod read;
mod scrub_points_column;
// A debug build's library fixture writes works on every device.
#[cfg(any(test, feature = "test-utils", debug_assertions, desktop))]
pub mod work_writes;
pub mod write;

use bae_store::query::*;
#[cfg(any(test, feature = "test-utils", debug_assertions, desktop))]
use file_writes::*;
use image_writes::*;
use read::*;
#[cfg(any(test, feature = "test-utils", debug_assertions, desktop))]
use work_writes::*;
use write::*;

/// The library's records and release storage over the store.
#[derive(Clone)]
pub struct Records {
    /// The store every read and write of the records runs through.
    store: Store,
    /// Where a row a write makes takes its fresh id: a new label known only
    /// by its name.
    ids: coven::IdSourceRef,
    /// How far each running whole read of a stored file has got.
    reads: RunningShares<coven::FileId>,
}

impl std::fmt::Debug for Records {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Records").finish_non_exhaustive()
    }
}

impl Records {
    // ── Records method conventions ───────────────────────────────────────
    //
    // Lookup methods come in two shapes, picked by where the ID came from. Using
    // the wrong one is a bug.
    //
    // 1. `find_*` — the ID came from the caller (a screen's action, an API parameter, a
    //    user-provided string). The row may not exist; the user could be looking
    //    at something since deleted. Returns `Result<Option<T>>`.
    //
    // 2. `get_*_for_*` — you're following a foreign key off a record you already
    //    read from the DB. The row MUST exist; if it doesn't, our data integrity
    //    is broken. Returns `Result<T>`, NOT Option, and takes the parent record
    //    rather than a raw ID string so it can't be called with a caller-provided
    //    ID. A missing row surfaces as `QueryReturnedNoRows`.

    pub fn new(store: Store, ids: coven::IdSourceRef) -> Self {
        Records { store, ids, reads: RunningShares::new(ShownRun::Furthest) }
    }
}
