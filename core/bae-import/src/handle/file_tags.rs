//! A candidate's file tags: what the stored reading says of each audio file
//! that is unchanged, and a new read of each that is not.

use super::*;

/// A candidate's file tags as [`ImportServiceHandle::read_file_tag_snapshot`]
/// found them, not yet stored.
pub(super) struct FileTagSnapshotRead {
    /// The candidate as stored when its reading was looked up.
    pub(super) candidate: crate::folder_scanner::FolderCandidate,
    pub(super) snapshot: crate::file_tag_snapshot::FileTagSnapshot,
}

impl ImportServiceHandle {
    /// The candidate's file tags as its audio files stand now: the stored
    /// reading's for each file whose size and modification time are those it
    /// was read under, and a read of each other file. A file whose size is no
    /// longer the scanned one is refused. Stores nothing; the caller decides
    /// whether the reading is kept.
    pub(super) async fn read_file_tag_snapshot(
        &self,
        candidate_key: &crate::CandidateKey,
        reader: std::sync::Arc<dyn crate::file_tag_reader::FileTagReader>,
    ) -> Result<FileTagSnapshotRead, crate::ImportError> {
        let missing = || crate::ImportError::Internal {
            detail: format!("{candidate_key} is not a scanned candidate"),
        };
        let crate::tables::DbCandidateFileTagSnapshot { entry, snapshot: stored_snapshot } = self
            .services
            .tables
            .load_candidate_file_tag_snapshot(candidate_key)
            .await?
            .ok_or_else(missing)?;
        let entry = entry
            .workable()
            .map_err(|reason| crate::ImportError::GroupingBlocked { reason })?
            .ok_or_else(missing)?;
        let candidate = entry.candidate;
        let mut audio_files = candidate.files.audio().cloned().collect::<Vec<_>>();
        let files = self.services.files.clone();
        let stop = self.tasks.stop_token();
        let inputs = crate::left_out::FolderInputs::new(self.services.diagnostics.clone(), None);
        let snapshot = self
            .services
            .diagnostics
            .blocking("read a candidate's file tags", move || {
                let observations =
                    crate::file_tag_snapshot::observe_audio_files(&audio_files, &stop)?;
                for (file, observed) in audio_files.iter_mut().zip(observations) {
                    file.version.modified_at_ns = observed.modified_at_ns;
                }
                crate::folder_scanner::FileReads::new(reader, files, inputs)
                    .given_up_by(stop)
                    .tag_snapshot(&audio_files, stored_snapshot.as_ref())
            })
            .await??;
        Ok(FileTagSnapshotRead { candidate, snapshot })
    }
}

#[cfg(test)]
#[path = "file_tags_tests.rs"]
mod tests;
