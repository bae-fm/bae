//! A library release as its editor reads it: the seed an editor opens on,
//! the reads the editor shows beside the form it holds ([`reads`]), and what a
//! save of the form reads, before it and again in its own write
//! ([`ReleaseSaveInputs`]).
//!
//! The editor holds its form ([`ReleaseEditForm`]); no table holds it. Each
//! read here takes the form in its request, and each live query reruns after
//! a write that changes what it read: an artist merged in the library, the
//! album renamed, a cover picked, the release deleted.

use super::person_standings::artist_field_of_json;
use super::*;
use bae_import_base::ReleaseEditForm;
use bae_import_base::ReleaseEditLoadError;
use bae_import_base::ReleaseEditSeed;
use bae_records::records::{editor_release_on, release_edit_rows::EditorRelease};
pub use layout::{release_edit_layout_on, store_release_edit_sheet_decisions_on};
pub use reads::EditorPartRead;
pub use save_inputs::{release_save_inputs_unchanged_on, ReleaseSaveInputs};
use seed::release_edit_seed;
pub use seed::ReleaseEditContext;

pub mod draft;
pub mod form_assignments;
pub mod layout;
pub mod person_fields;
pub mod reads;
pub mod save_inputs;
pub mod seed;

/// Why bae can't read the seed of a release, so an editor can't open on it.
#[derive(Debug, thiserror::Error)]
pub enum ReleaseEditSeedRefusal {
    /// The library holds no release of this id.
    #[error("release {0} is not in the library")]
    ReleaseMissing(String),
    /// The library holds the release in a shape the editor can't read.
    #[error(transparent)]
    Unreadable(#[from] ReleaseEditLoadError),
}

/// The seed of the release `release_id` from its rows, or why there is none.
fn seed_of(
    release_id: &str,
    rows: Option<EditorRelease>,
) -> Result<Result<ReleaseEditSeed, ReleaseEditSeedRefusal>, DbError> {
    Ok(match rows {
        None => Err(ReleaseEditSeedRefusal::ReleaseMissing(release_id.to_string())),
        Some(rows) => {
            release_edit_seed(rows.decoded()?.into()).map_err(ReleaseEditSeedRefusal::from)
        }
    })
}

/// The seed of the release `release_id` as the write `sql` finds it.
fn seed_on(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<Result<ReleaseEditSeed, ReleaseEditSeedRefusal>, DbError> {
    seed_of(release_id, editor_release_on(sql, release_id)?)
}

/// The form an editor opens on the release `release_id` as the write `sql`
/// holds it: what a save hands its editor once it has written the release.
pub fn release_edit_form_on(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<ReleaseEditForm, DbError> {
    match seed_on(sql, release_id)? {
        Ok(seed) => Ok(ReleaseEditForm::opened_on(release_id.to_string(), seed)),
        Err(refusal) => {
            Err(DbError::unreadable(format!("release {release_id} as an editor reads it"), refusal))
        }
    }
}

impl ImportTables {
    /// The form an editor opens with on the release `release_id` as the
    /// library holds it now: nothing edited, applied or picked.
    pub async fn read_release_edit_form(
        &self,
        release_id: &str,
    ) -> Result<Result<ReleaseEditForm, ReleaseEditSeedRefusal>, DbError> {
        let release_id = release_id.to_string();
        let read_id = release_id.clone();
        self.store
            .read(move |sql| editor_release_on(&sql, &read_id))
            .process(move |rows| {
                Ok(seed_of(&release_id, rows)?
                    .map(|seed| ReleaseEditForm::opened_on(release_id.clone(), seed)))
            })
            .await
    }

    /// The values clearing `form` puts in its place: no album title, artist
    /// or year, a blank pressing, and each track untitled, credited to the
    /// album's artists and with no listed length, role or work, on the
    /// mediums and at the places the library holds for the release.
    pub async fn cleared_release_edit_values(
        &self,
        form: &ReleaseEditForm,
    ) -> Result<bae_import_base::LibraryDraft, DbError> {
        let release_id = form.release_id.clone();
        let layout = self
            .store
            .read(move |sql| {
                bae_records::records::layout::laid_out_on(
                    &sql,
                    &bae_records::records::layout::LibraryLayout {
                        release_id: release_id.clone(),
                        basis: bae_records::records::layout::LayoutBasis::Stored,
                        moves: "[]".to_owned(),
                        edits: bae_records::records::sheet_files::NO_SHEET_EDITS.to_owned(),
                    },
                )
            })
            .await?
            .layout;
        Ok(bae_import_base::LibraryDraft {
            album_title: String::new(),
            album_person_assignments: Vec::new(),
            album_year: String::new(),
            pressing: bae_import_base::RawPressingEdit::from_pressing(
                &bae_types::pressing::Pressing::blank(),
            ),
            mediums: layout.mediums,
            tracks: layout
                .tracks
                .into_iter()
                .map(|track| bae_import_base::DraftTrack {
                    edit: bae_import_base::RawTrackEdit {
                        id: track.track_id.clone(),
                        title: String::new(),
                        person_assignments: bae_import_base::TrackPersonAssignments::AlbumPeople,
                        file: bae_import_base::LibraryTrack(track.track_id),
                    },
                    place: track.place,
                    stated_length_ms: None,
                    roles: Vec::new(),
                    works: Vec::new(),
                })
                .collect(),
            release_roles: Vec::new(),
            works: Default::default(),
        })
    }

    /// The release `release_id` as the editor reads it, from one read.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_release_edit_context(
        &self,
        release_id: &str,
    ) -> Result<Option<ReleaseEditContext>, DbError> {
        let release_id = release_id.to_string();
        self.store
            .read(move |sql| editor_release_on(&sql, &release_id))
            .process(|rows| rows.map(|rows| Ok(rows.decoded()?.into())).transpose())
            .await
    }
}
