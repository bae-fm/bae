//! A candidate's file tags: the stored reading while its audio is unchanged,
//! a new reading otherwise.

use super::*;

#[derive(PartialEq, Eq)]
enum FileTagSnapshotMatch {
    Current,
    CandidateChanged,
    AudioChanged,
}

fn file_tag_snapshot_match(
    snapshot: &crate::file_tag_snapshot::FileTagSnapshot,
    scan_generation: u64,
    file_edit_revision: u64,
    observations: &[crate::file_tag_snapshot::FileObservation],
) -> FileTagSnapshotMatch {
    if snapshot.scan_generation != scan_generation
        || snapshot.file_edit_revision != file_edit_revision
    {
        return FileTagSnapshotMatch::CandidateChanged;
    }
    if snapshot.files.iter().map(|fact| &fact.observation).eq(observations) {
        FileTagSnapshotMatch::Current
    } else {
        FileTagSnapshotMatch::AudioChanged
    }
}

/// A candidate's file tags as [`ImportServiceHandle::read_file_tag_snapshot`]
/// found them, not yet stored.
pub(super) struct FileTagSnapshotRead {
    /// The candidate as stored when its reading was looked up.
    pub(super) candidate: crate::folder_scanner::FolderCandidate,
    pub(super) snapshot: crate::file_tag_snapshot::FileTagSnapshot,
}

impl ImportServiceHandle {
    /// The stored reading while the candidate and its audio files are unchanged,
    /// a new reading otherwise. Stores nothing; the caller decides whether the
    /// reading is kept.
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
        let scan_generation = entry.generation;
        let candidate = entry.candidate;
        let audio_files = candidate.files.audio().cloned().collect::<Vec<_>>();
        let file_edit_revision = candidate.file_edit_revision;
        let lease = bae_store::lease_one(&self.services.files).await;
        let stop = self.tasks.stop_token();
        let snapshot = self
            .services
            .diagnostics
            .blocking("read a candidate's file tags", move || {
                let observations =
                    crate::file_tag_snapshot::observe_audio_files(&audio_files, &stop)?;
                if let Some(snapshot) = stored_snapshot.filter(|snapshot| {
                    file_tag_snapshot_match(
                        snapshot,
                        scan_generation,
                        file_edit_revision,
                        &observations,
                    ) == FileTagSnapshotMatch::Current
                }) {
                    return Ok::<_, crate::ImportError>(snapshot);
                }
                crate::file_tag_snapshot::extract_file_tag_snapshot(
                    &audio_files,
                    scan_generation,
                    file_edit_revision,
                    reader.as_ref(),
                    &lease,
                    &stop,
                )
            })
            .await??;
        Ok(FileTagSnapshotRead { candidate, snapshot })
    }
}

#[cfg(test)]
#[path = "file_tags_tests.rs"]
mod tests;
