//! The write of an identification's verdict.

use super::*;

/// What one verdict write did.
#[derive(Debug)]
pub(crate) enum VerdictWrite {
    /// The candidate can no longer be answered, or its files are not the ones
    /// the run read.
    Refused,
    /// The row landed. `import_asked`: a person asked, while the release the
    /// answer picks unattended was read, for the candidate to be imported once
    /// it was stored. `cover_to_fetch`: the pick's cover is still to fetch, and
    /// its row carries that ask.
    Stored { import_asked: bool, cover_to_fetch: bool },
}

/// What the write of a check's verdict did.
#[derive(Debug)]
pub(crate) enum CheckWrite {
    /// The check is owed no more, or the candidate can no longer be answered.
    Refused,
    /// The check's answer landed. `cover_to_fetch`: the candidate's cover is
    /// still to fetch, its pick's or an earlier answer's, and the fetch's end
    /// decides the automatic import.
    Stored { cover_to_fetch: bool },
}

impl ImportServiceHandle {
    /// Store the verdict a check of `candidate_key`'s stored answer against its
    /// pictures reached, under the commit lock.
    pub(crate) async fn save_check_verdict_if_current(
        &self,
        candidate_key: &crate::CandidateKey,
        row: &crate::tables::NewImportCandidateVerdict,
    ) -> Result<CheckWrite, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        let row = row.clone();
        self.committed(async move {
            let _commit =
                this.services.folder_state_commit.lock("store a check against pictures").await;
            let landed = this
                .services
                .tables
                .store_check_verdict(&row, &candidate_key, this.services.ids.as_ref())
                .await?;
            let Some(landed) = landed else {
                return Ok(CheckWrite::Refused);
            };
            #[cfg(any(test, feature = "test-utils"))]
            this.runtime.tell_every_change(std::iter::once(&candidate_key)).await;
            Ok(CheckWrite::Stored { cover_to_fetch: landed.cover_to_fetch })
        })
        .await
    }

    /// Store the verdict `run` reached, unless the candidate can no longer be
    /// answered or its files are not the ones the verdict answers, which the
    /// write reads inside its own transaction. It runs under the commit lock,
    /// and a caller torn down mid-write undoes nothing.
    ///
    /// A verdict that lands ends `run`'s identification of the candidate in
    /// its own transaction: no read sees the verdict beside the run, or the
    /// run gone without its verdict. A refused one and a write that fails
    /// leave the candidate standing at its answer, which the settle ends.
    pub(crate) async fn save_candidate_verdict_if_current(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
        row: &crate::tables::NewImportCandidateVerdict,
    ) -> Result<VerdictWrite, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        let row = row.clone();
        self.committed(async move {
            let _commit =
                this.services.folder_state_commit.lock("store an identification verdict").await;
            let landed = this
                .services
                .tables
                .store_run_verdict(&row, &candidate_key, run, this.services.ids.as_ref())
                .await?;
            let Some(landed) = landed else {
                return Ok(VerdictWrite::Refused);
            };
            // The verdict's write ended the answer, and what its run
            // published, inside it.
            #[cfg(any(test, feature = "test-utils"))]
            this.runtime
                .tell_every_change(std::iter::once(&candidate_key).chain(&landed.copies))
                .await;
            Ok(VerdictWrite::Stored {
                import_asked: landed.ended.ended_with_import_asked(),
                cover_to_fetch: landed.cover_to_fetch,
            })
        })
        .await
    }
}

#[cfg(test)]
#[path = "verdict_write_tests.rs"]
mod tests;
