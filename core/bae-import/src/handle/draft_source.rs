//! The draft's source, short of a pick: clearing the draft, keeping it over
//! what a lookup offered, and unlinking its release; the stored preparation
//! each draft write starts from; and the announcement each one makes.

use super::*;

impl ImportServiceHandle {
    /// The candidate's stored preparation, for a write about to replace its
    /// draft.
    pub(super) async fn metadata_write_base(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<
        (crate::folder_scanner::FolderCandidate, crate::tables::preparations::StoredPreparation),
        crate::ImportError,
    > {
        let tables = self.services.tables.clone();
        let (candidate, stored, ()) = self
            .metadata_write_base_read_by(candidate_key, |content_hash| async move {
                Ok(tables.load_candidate_preparation(&content_hash).await?.map(|read| (read, ())))
            })
            .await?;
        Ok((candidate, stored))
    }

    /// [`Self::metadata_write_base`] with the preparation read by `read`,
    /// which the content hash is handed to, and whatever else the same read
    /// returns beside it.
    pub(super) async fn metadata_write_base_read_by<Beside, Read>(
        &self,
        candidate_key: &crate::CandidateKey,
        read: impl FnOnce(String) -> Read,
    ) -> Result<
        (
            crate::folder_scanner::FolderCandidate,
            crate::tables::preparations::StoredPreparation,
            Beside,
        ),
        crate::ImportError,
    >
    where
        Read: std::future::Future<
            Output = Result<
                Option<(crate::tables::CandidatePreparationRead, Beside)>,
                bae_store::DbError,
            >,
        >,
    {
        let candidate = self.require_release_candidate(candidate_key).await?;
        let (read, beside) = read(candidate.files.content_hash()).await?.ok_or_else(|| {
            crate::ImportError::Internal {
                detail: format!("{candidate_key} has no stored import preparation"),
            }
        })?;
        Ok((candidate, crate::tables::preparations::stored_of(read)?, beside))
    }

    /// Clear the candidate's draft, keeping its file decisions and its release
    /// link. Like a pick, it ends the candidate's identification and announces
    /// the change.
    pub async fn clear_candidate_metadata(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            let revision = this.clear_candidate_metadata_write(candidate_key.clone()).await?;
            this.identification_ended(&candidate_key).await;
            this.announce_metadata_changed(candidate_key);
            Ok(revision)
        })
        .await
    }

    async fn clear_candidate_metadata_write(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let (candidate, stored) = self.metadata_write_base(&candidate_key).await?;
        let current = stored.preparation;
        let content_hash = candidate.files.content_hash();
        let mut draft =
            self.services.tables.load_blank_draft(&content_hash).await?.ok_or_else(|| {
                crate::candidate_standing::CandidateStateRefusal::NoState(content_hash.clone())
            })?;
        crate::pane::keep_row_identities(&mut draft.tracks, &current.metadata.draft.tracks);
        let _commit = self.services.folder_state_commit.lock("clear metadata").await;
        self.services
            .tables
            .apply_source(
                &crate::CandidateAsRead {
                    content_hash: content_hash.clone(),
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: current.metadata_revision,
                },
                &candidate_key,
                &crate::CandidateMetadataDraft { draft, provenance: None, cover: None },
                self.services.ids.as_ref(),
            )
            .await
    }

    /// Keep the candidate's own draft over what its stored lookup offered:
    /// none of the releases it found is the folder's, or it found none. The
    /// candidate is linked to no release and the draft stays as it is; the
    /// decision goes with the verdict, so identifying the candidate again
    /// starts without it.
    pub async fn keep_candidate_draft(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let this = self.clone();
        self.committed(async move { this.keep_candidate_draft_write(candidate_key).await }).await
    }

    async fn keep_candidate_draft_write(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let (candidate, stored) = self.metadata_write_base(&candidate_key).await?;
        let current = stored.preparation;
        let content_hash = candidate.files.content_hash();
        let _commit = self.services.folder_state_commit.lock("keep the folder's own draft").await;
        self.services
            .tables
            .keep_own_draft(
                &candidate_key,
                &crate::CandidateAsRead {
                    content_hash: content_hash.clone(),
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: current.metadata_revision,
                },
            )
            .await
    }

    /// Unlink the candidate from its release. The draft stays as it is.
    pub async fn unlink_candidate_release(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            let revision = this.unlink_candidate_release_write(candidate_key.clone()).await?;
            this.announce_metadata_changed(candidate_key);
            Ok(revision)
        })
        .await
    }

    async fn unlink_candidate_release_write(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<u64, crate::ImportError> {
        let (candidate, stored) = self.metadata_write_base(&candidate_key).await?;
        let current = stored.preparation;
        let content_hash = candidate.files.content_hash();
        let _commit = self.services.folder_state_commit.lock("unlink the release").await;
        self.services
            .tables
            .unlink(
                &candidate_key,
                &crate::CandidateAsRead {
                    content_hash,
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: current.metadata_revision,
                },
            )
            .await
    }

    pub(crate) fn announce_metadata_changed(&self, candidate_key: crate::CandidateKey) {
        self.services
            .event_tx
            .send(ImportEvent::Scan(ScanEvent::CandidateMetadataChanged { candidate_key }));
    }
}

#[cfg(test)]
#[path = "draft_source_tests.rs"]
mod tests;
