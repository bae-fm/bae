//! The pane's own writes: the cover, the album fields, and the track rows.
//! Each loads the candidate, changes the one thing the control changed, and
//! saves it whole under the next metadata revision.

use crate::preparations::{CandidateAsRead, CandidatePreparation, CoverAsRead};
use crate::{
    CandidateSaveExpectation, CandidateSaveExtras, CandidateSaved, ImportTables, PickCoverChange,
};
use bae_import_base::candidate_standing::{CandidateStateRefusal, TrackEditRefusal};
use bae_import_base::CandidateDraft;
use bae_import_base::TrackPersonAssignments;

impl ImportTables {
    /// Record the cover the person chose for this candidate, with the bytes
    /// fetched for a remote one. Refused when the files or the cover the pick
    /// replaces are no longer as `read`, or the draft was read from a new source
    /// since. The person's cover ends the fetch of the pick's, and the write
    /// returns, with the new metadata revision, what that leaves to decide;
    /// `None` when no cover was to fetch.
    pub async fn set_prepared_cover(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        read: &CoverAsRead,
        cover: &bae_import_base::cover_art::PreparedCover,
    ) -> Result<(u64, Option<crate::EndedPickCover>), bae_import_base::ImportError> {
        let cover = cover.clone();
        self.edit_candidate(
            candidate_path,
            &read.content_hash,
            read.file_edit_revision,
            None,
            Some(PickCoverChange::End),
            move |prep| {
                read.verify(prep)?;
                prep.metadata.cover = Some(cover);
                Ok(())
            },
        )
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
        ids: coven::IdSourceRef,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_candidate(
            candidate_path,
            content_hash,
            expected_file_edit_revision,
            None,
            None,
            move |prep| {
                edit.apply(&mut prep.metadata.draft, &mut || ids.new_id().to_string())?;
                Ok(())
            },
        )
        .await
        .map(|(revision, _)| revision)
    }

    /// Make `edit` to the album artists stored for the candidate. An edit that
    /// leaves none is refused because every savable album has an artist.
    ///
    /// Like a typed field, the edit is made to what is stored, so it pins the
    /// file shape alone.
    pub async fn edit_album_people_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        content_hash: &str,
        expected_file_edit_revision: u64,
        edit: bae_import_base::CreditsEdit,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_candidate(
            candidate_path,
            content_hash,
            expected_file_edit_revision,
            None,
            None,
            move |prep| {
                let draft = &mut prep.metadata.draft;
                let mut credits = std::mem::take(&mut draft.album_person_assignments);
                edit.apply(&mut credits);
                if credits.is_empty() {
                    return Err(bae_import_base::EditValidationError::NoAlbumPerson.into());
                }
                draft.album_person_assignments =
                    bae_import_base::Credited::normalized_list(credits);
                Ok(())
            },
        )
        .await
        .map(|(revision, _)| revision)
    }

    /// Make `change` to the stored mapping-table row `id`. Refused when no row
    /// `id` plays `file`, the audio it played where the person saw it.
    pub async fn change_track_prepared(
        &self,
        candidate_path: &bae_import_base::CandidateKey,
        content_hash: &str,
        expected_file_edit_revision: u64,
        id: &str,
        file: Option<&bae_import_base::AudioFile>,
        change: bae_import_base::TrackChange,
    ) -> Result<u64, bae_import_base::ImportError> {
        self.edit_candidate(
            candidate_path,
            content_hash,
            expected_file_edit_revision,
            None,
            None,
            move |prep| apply_track_change(&mut prep.metadata.draft, id, file, change),
        )
        .await
        .map(|(revision, _)| revision)
    }

    /// Replace the candidate's ordered album-artist override. An empty list is
    /// refused.
    #[cfg(any(test, feature = "test-utils"))]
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
            None,
            change,
        )
        .await
        .map(|(revision, _)| revision)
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
    /// file shape alone. A cover pick leaves it `None` too, and its `change`
    /// compares what the pick depends on.
    async fn edit_candidate(
        &self,
        key: &bae_import_base::CandidateKey,
        content_hash: &str,
        expected_file_edit_revision: u64,
        expected_metadata_revision: Option<u64>,
        pick_cover: Option<PickCoverChange>,
        change: impl FnOnce(&mut CandidatePreparation) -> Result<(), bae_import_base::ImportError>,
    ) -> Result<(u64, Option<crate::EndedPickCover>), bae_import_base::ImportError> {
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
            .save_candidate_preparation(
                prep,
                expected,
                CandidateSaveExtras { pick_cover, ..CandidateSaveExtras::default() },
            )
            .await?
        {
            CandidateSaved::Landed { ended_fetch, .. } => Ok((revision, ended_fetch)),
            CandidateSaved::Superseded => {
                Err(CandidateStateRefusal::Superseded(content_hash.to_string()).into())
            }
            CandidateSaved::CoverRefused(refusal) => Err(refusal.into()),
        }
    }
}

/// Make `change`, to the title or to the artists, to the row `id` that plays
/// `file`. A row's audio is the folder's, so a row that now plays other audio
/// is not the row the person saw, and the change is refused as for a row that
/// is gone. No metadata revision is checked first: another write can take the
/// row before the change arrives.
fn apply_track_change(
    draft: &mut CandidateDraft,
    id: &str,
    file: Option<&bae_import_base::AudioFile>,
    change: bae_import_base::TrackChange,
) -> Result<(), bae_import_base::ImportError> {
    let track = draft
        .tracks
        .iter_mut()
        .find(|track| track.edit.id == id && file == Some(&track.edit.file))
        .ok_or_else(|| change.gone_row(id, TrackEditRefusal::NotARow))?;
    change.apply(&mut track.edit);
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
