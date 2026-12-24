//! The pane's own writes: the cover, the album fields, and the track rows.
//!
//! Each one is stored the moment the control is used, keyed by the
//! candidate's content hash. Nothing is sent: the tables are
//! device-local, so the per-candidate live query sees the commit and the pane
//! redraws from it.

use super::*;

/// The candidate a pane edit of its draft is composed against: its key, and
/// the revisions it stood at when read.
struct DraftEditBase {
    candidate_path: crate::CandidateKey,
    candidate: crate::CandidateAsRead,
}

impl ImportServiceHandle {
    /// Record the cover the user chose for this candidate.
    pub async fn set_candidate_cover(
        &self,
        candidate_key: &crate::CandidateKey,
        cover: crate::CoverSelection,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move { this.set_candidate_cover_write(&candidate_key, cover).await })
            .await
    }

    async fn set_candidate_cover_write(
        &self,
        candidate_key: &crate::CandidateKey,
        cover: crate::CoverSelection,
    ) -> Result<(), crate::ImportError> {
        let candidate = self.require_release_candidate(candidate_key).await?;
        let hash = candidate.files.content_hash();
        let revision = self
            .services
            .tables
            .load_import_candidate_state(&hash)
            .await?
            .ok_or_else(|| crate::ImportError::Internal {
                detail: format!("{candidate_key} has no stored candidate state"),
            })?
            .metadata_revision;
        let cover = match cover {
            crate::CoverSelection::Remote(image, source) => {
                let fetched = self.services.remote_images.fetch_required(&image.url).await?;
                crate::cover_art::PreparedCover::Remote { image, source, fetched }
            }
            crate::CoverSelection::Local(file_id) => {
                crate::cover_art::PreparedCover::Local(file_id)
            }
            crate::CoverSelection::Embedded(source_file_id) => {
                crate::cover_art::PreparedCover::Embedded(source_file_id)
            }
        };
        let _commit = self.services.folder_state_commit.lock("set the cover").await;
        self.services
            .tables
            .set_prepared_cover(
                &candidate.key(),
                &crate::CandidateAsRead {
                    content_hash: hash,
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: revision,
                },
                &cover,
            )
            .await?;
        Ok(())
    }

    /// Pick the library album `album_id` for this candidate to join, over
    /// the one its records name, or (`None`) leave it to its records.
    pub async fn set_candidate_album(
        &self,
        candidate_key: &crate::CandidateKey,
        pick: crate::AlbumPick,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            this.services.tables.set_candidate_album_pick(&candidate_key, pick).await
        })
        .await
    }

    /// Record one album-level field the user typed or chose.
    pub async fn set_candidate_edit_field(
        &self,
        candidate_key: &crate::CandidateKey,
        edit: crate::DraftFieldEdit,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(
            async move { this.set_candidate_edit_field_write(&candidate_key, edit).await },
        )
        .await
    }

    async fn set_candidate_edit_field_write(
        &self,
        candidate_key: &crate::CandidateKey,
        edit: crate::DraftFieldEdit,
    ) -> Result<(), crate::ImportError> {
        let candidate = self.require_release_candidate(candidate_key).await?;
        let hash = candidate.files.content_hash();
        let _commit = self.services.folder_state_commit.lock("edit a field").await;
        self.services
            .tables
            .set_field_prepared(&candidate.key(), &hash, candidate.file_edit_revision, edit)
            .await?;
        Ok(())
    }

    /// Make `edit` to the album artists stored for the candidate: existing
    /// library artists, new artist seeds, or both. The stored assignments
    /// remain typed until import resolves them, so matching names never imply
    /// identity.
    pub async fn edit_candidate_album_people(
        &self,
        candidate_key: &crate::CandidateKey,
        edit: crate::CreditsEdit,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(
            async move { this.edit_candidate_album_people_write(&candidate_key, edit).await },
        )
        .await
    }

    async fn edit_candidate_album_people_write(
        &self,
        candidate_key: &crate::CandidateKey,
        edit: crate::CreditsEdit,
    ) -> Result<(), crate::ImportError> {
        let candidate = self.require_release_candidate(candidate_key).await?;
        let hash = candidate.files.content_hash();
        let _commit = self.services.folder_state_commit.lock("edit album artists").await;
        self.services
            .tables
            .edit_album_people_prepared(&candidate.key(), &hash, candidate.file_edit_revision, edit)
            .await?;
        Ok(())
    }

    /// Make `change` to the stored mapping-table row `id`, which played `file`
    /// where the person saw it.
    pub async fn change_candidate_track(
        &self,
        candidate_key: &crate::CandidateKey,
        id: String,
        file: Option<crate::AudioFile>,
        change: crate::TrackChange,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            this.change_candidate_track_write(&candidate_key, &id, file, change).await
        })
        .await
    }

    async fn change_candidate_track_write(
        &self,
        candidate_key: &crate::CandidateKey,
        id: &str,
        file: Option<crate::AudioFile>,
        change: crate::TrackChange,
    ) -> Result<(), crate::ImportError> {
        let candidate = self.require_release_candidate(candidate_key).await?;
        let hash = candidate.files.content_hash();
        let _commit = self.services.folder_state_commit.lock("edit a track").await;
        self.services
            .tables
            .change_track_prepared(
                &candidate.key(),
                &hash,
                candidate.file_edit_revision,
                id,
                file.as_ref(),
                change,
            )
            .await?;
        Ok(())
    }

    /// Set the same artist assignments on every named mapping-table row as one
    /// edit, preserving each row's title and audio mapping.
    pub async fn set_candidate_track_people(
        &self,
        candidate_key: &crate::CandidateKey,
        track_ids: Vec<String>,
        assignments: crate::TrackPersonAssignments,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            this.set_candidate_track_people_write(&candidate_key, track_ids, assignments).await
        })
        .await
    }

    async fn set_candidate_track_people_write(
        &self,
        candidate_key: &crate::CandidateKey,
        track_ids: Vec<String>,
        assignments: crate::TrackPersonAssignments,
    ) -> Result<(), crate::ImportError> {
        let base = self.draft_edit_base(candidate_key).await?;
        let _commit = self.services.folder_state_commit.lock("set track artists").await;
        self.services
            .tables
            .set_track_people_prepared(
                &base.candidate_path,
                &base.candidate,
                &track_ids,
                &assignments,
            )
            .await?;
        Ok(())
    }

    /// The candidate at `candidate_key` as an edit of its draft reads it, or
    /// the refusal for one whose stored preparation is not of the files the
    /// scan lists.
    async fn draft_edit_base(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<DraftEditBase, crate::ImportError> {
        let (candidate, stored) = self.metadata_write_base(candidate_key).await?;
        let preparation = stored.preparation;
        let hash = candidate.files.content_hash();
        if !preparation.file_edits.is_at_revision(candidate.file_edit_revision) {
            return Err(crate::ImportError::Internal {
                detail: format!("{candidate_key} changed before its edit was prepared"),
            });
        }
        Ok(DraftEditBase {
            candidate_path: candidate.key(),
            candidate: crate::CandidateAsRead {
                content_hash: hash,
                file_edit_revision: preparation.file_edits.revision,
                metadata_revision: preparation.metadata_revision,
            },
        })
    }
}

/// Writes of a whole value, as a test's setup states it.
#[cfg(any(test, feature = "test-utils"))]
impl ImportServiceHandle {
    /// Store `assignments` as the candidate's album artists.
    pub async fn set_candidate_album_people(
        &self,
        candidate_key: &crate::CandidateKey,
        assignments: Vec<crate::Credited>,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            let assignments = crate::Credited::normalized_list(assignments);
            let base = this.draft_edit_base(&candidate_key).await?;
            let _commit = this.services.folder_state_commit.lock("set album artists").await;
            this.services
                .tables
                .set_album_people_prepared(&base.candidate_path, &base.candidate, &assignments)
                .await?;
            Ok(())
        })
        .await
    }

    /// Store `track` as a mapping-table row.
    pub async fn set_candidate_track_edit(
        &self,
        candidate_key: &crate::CandidateKey,
        mut track: crate::RawTrackEdit,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            track.person_assignments.normalize();
            let base = this.draft_edit_base(&candidate_key).await?;
            let _commit = this.services.folder_state_commit.lock("edit a track").await;
            this.services
                .tables
                .set_track_edit_prepared(&base.candidate_path, &base.candidate, &track)
                .await?;
            Ok(())
        })
        .await
    }
}

#[cfg(test)]
#[path = "edits_tests.rs"]
mod tests;
