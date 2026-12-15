//! The pane's own writes: the cover, the album fields, and the track rows.
//! Each loads the candidate, changes the one thing the control changed, and
//! saves it whole under the next metadata revision.

use crate::preparations::{CandidateAsRead, CandidatePreparation};
use crate::{CandidateSaveExpectation, CandidateSaveExtras, CandidateSaved, ImportTables};
use bae_import_base::candidate_standing::{CandidateStateRefusal, TrackEditRefusal};
use bae_import_base::CandidateDraft;
use bae_import_base::TrackPersonAssignments;

impl ImportTables {
    /// Record the cover the person chose for this candidate, with the bytes
    /// fetched for a remote one.
    pub async fn set_prepared_cover(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        cover: &bae_import_base::cover_art::PreparedCover,
    ) -> Result<u64, bae_import_base::ImportError> {
        let cover = cover.clone();
        self.edit_read_candidate(candidate_path, read, move |prep| {
            prep.metadata.cover = Some(cover);
            Ok(())
        })
        .await
    }

    /// An album field, typed or chosen, which stands on its own: it carries no prepared
    /// answers and does not read the rest of the draft, so it pins the file
    /// shape it was typed over and nothing else. That is why it takes the
    /// hash and the file revision rather than a whole
    /// [`CandidateAsRead`] — its caller never reads a metadata revision.
    pub async fn set_field_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        content_hash: &str,
        expected_file_edit_revision: u64,
        edit: bae_import_base::DraftFieldEdit,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_candidate(
            candidate_path,
            content_hash,
            expected_file_edit_revision,
            None,
            move |prep| {
                edit.apply(&mut prep.metadata.draft);
                Ok(())
            },
        )
        .await
    }

    /// Replace the candidate's ordered album-artist override. An empty list is
    /// refused because every savable album has an artist; deleting the whole
    /// candidate edit resets the override to its metadata draft.
    pub async fn set_album_people_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        assignments: &[bae_import_base::Credited],
    ) -> Result<u64, bae_import_base::ImportError> {
        if assignments.is_empty() {
            return Err(bae_import_base::EditValidationError::NoAlbumPerson.into());
        }
        let assignments = assignments.to_vec();
        self.edit_read_candidate(candidate_path, read, move |prep| {
            prep.metadata.draft.album_person_assignments = assignments;
            Ok(())
        })
        .await
    }

    /// Record one mapping-table row the user changed.
    pub async fn set_track_edit_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        row: &bae_import_base::RawTrackEdit,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_read_candidate(candidate_path, read, |prep| {
            apply_track_edit(&mut prep.metadata.draft, row)
        })
        .await
    }

    pub async fn set_track_people_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        track_ids: &[String],
        assignments: &TrackPersonAssignments,
    ) -> Result<u64, bae_import_base::ImportError> {
        if track_ids.is_empty() {
            return Err(TrackEditRefusal::NoTrackNamed.into());
        }
        self.edit_read_candidate(candidate_path, read, |prep| {
            fill_track_people(&mut prep.metadata.draft, track_ids, assignments)
        })
        .await
    }

    /// A pane edit composed against the candidate as `read`: refused when
    /// the scan no longer lists it at that file revision, it may no longer be
    /// edited, or either revision moved.
    async fn edit_read_candidate(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CandidateAsRead,
        change: impl FnOnce(&mut CandidatePreparation) -> Result<(), bae_import_base::ImportError>,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_candidate(
            candidate_path,
            &read.content_hash,
            read.file_edit_revision,
            Some(read.metadata_revision),
            change,
        )
        .await
    }

    /// Load one candidate, change its metadata, and save it whole under the
    /// next metadata revision, as the person's draft.
    ///
    /// `key` names the candidate edited, which the save refuses unless the
    /// scan still lists it at the expected file revision and it may still be
    /// edited; the revision expectations are checked against
    /// the loaded value, and the save re-checks them in its transaction. A
    /// metadata expectation left `None` is the loaded value itself: a typed
    /// field is independent of the draft it is typed over, so it pins the
    /// file shape alone.
    async fn edit_candidate(
        &self,
        key: &bae_import_base::CandidateKey,
        content_hash: &str,
        expected_file_edit_revision: u64,
        expected_metadata_revision: Option<u64>,
        change: impl FnOnce(&mut CandidatePreparation) -> Result<(), bae_import_base::ImportError>,
    ) -> Result<u64, bae_import_base::ImportError> {
        let mut prep = self
            .load_stored(content_hash)
            .await?
            .ok_or_else(|| CandidateStateRefusal::NoState(content_hash.to_string()))?;
        if !prep.file_edits.is_at_revision(expected_file_edit_revision) {
            return Err(CandidateAsRead::files_moved(content_hash, expected_file_edit_revision));
        }
        if let Some(expected) = expected_metadata_revision {
            if prep.metadata_revision != expected {
                return Err(CandidateAsRead::metadata_moved(content_hash, expected));
            }
        }
        let expected = CandidateSaveExpectation {
            edit_revision: prep.file_edits.revision,
            metadata_revision: prep.metadata_revision,
            editing: Some(key.clone()),
        };
        change(&mut prep)?;
        // An edit is the person working on the draft, whoever wrote it before:
        // after it, the draft is their answer rather than what identification
        // or the folder's tags proposed.
        prep.author = bae_import_base::MetadataAuthor::Person;
        prep.metadata_revision += 1;
        let revision = prep.metadata_revision;
        match self
            .save_candidate_preparation(prep, expected, CandidateSaveExtras::default())
            .await?
        {
            CandidateSaved::Landed(_) => Ok(revision),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(content_hash.to_string()).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }
}

/// Replace one row's title and artists. Its audio is the folder's, so a row
/// edit that changes it is refused; its place is not in the edit at all.
fn apply_track_edit(
    draft: &mut CandidateDraft,
    row: &bae_import_base::RawTrackEdit,
) -> Result<(), bae_import_base::ImportError> {
    let track = draft
        .tracks
        .iter_mut()
        .find(|track| track.edit.id == row.id)
        .ok_or_else(|| TrackEditRefusal::NotARow(row.id.clone()))?;
    if row.file.as_ref() != Some(&track.edit.file) {
        return Err(TrackEditRefusal::AudioChanged(row.id.clone()).into());
    }
    track.edit.title.clone_from(&row.title);
    track.edit.person_assignments.clone_from(&row.person_assignments);
    Ok(())
}

fn fill_track_people(
    draft: &mut CandidateDraft,
    track_ids: &[String],
    assignments: &TrackPersonAssignments,
) -> Result<(), bae_import_base::ImportError> {
    for track_id in track_ids {
        let track = draft
            .tracks
            .iter_mut()
            .find(|track| &track.edit.id == track_id)
            .ok_or_else(|| TrackEditRefusal::NotARow(track_id.clone()))?;
        track.edit.person_assignments = assignments.clone();
    }
    Ok(())
}

#[cfg(test)]
#[path = "pane_edits_tests.rs"]
pub mod tests;
