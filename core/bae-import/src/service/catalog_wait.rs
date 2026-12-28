//! What an import shows while it prepares: the step it is at, or, while
//! MusicBrainz turns everyone away and keeps one of the step's calls waiting,
//! that MusicBrainz is busy.

use super::{ImportRun, ImportService};
use crate::types::{ImportProgress, ImportStep, PrepareStep};
use bae_catalogs::rate_limiter::CallWork;
use std::future::Future;

impl ImportService {
    /// Write that the import of `run` stands at the preparation step `step`,
    /// and say so once it is written.
    pub(super) async fn prepare_at(
        &self,
        run: ImportRun<'_>,
        step: PrepareStep,
    ) -> Result<(), crate::ImportError> {
        self.event_tx
            .send_once_written(
                crate::ImportEvent::ImportProgress {
                    candidate_key: run.candidate_key.clone(),
                    progress: ImportProgress::Preparing {
                        import_id: run.import_id.to_string(),
                        step,
                    },
                },
                self.runtime.move_import(
                    run.candidate_key,
                    run.import_id,
                    Some(ImportStep::Preparing(step)),
                ),
            )
            .await
    }

    /// Run `asking`, the part of the step `step` of `run`'s import that asks
    /// the catalogs, its calls part of `work`. While MusicBrainz keeps one of
    /// them waiting by turning everyone away, the import stands at
    /// [`PrepareStep::MusicBrainzBusy`], and at `step` again once it answers.
    /// An error of `asking` is left to the write that ends the import.
    pub(super) async fn asking_catalogs<T>(
        &self,
        run: ImportRun<'_>,
        step: PrepareStep,
        work: CallWork,
        asking: impl Future<Output = Result<T, crate::ImportError>>,
    ) -> Result<T, crate::ImportError> {
        tokio::pin!(asking);
        let mut busy = false;
        let answered = loop {
            tokio::select! {
                biased;
                answered = &mut asking => break answered?,
                () = self.catalogs.musicbrainz_held_up(work, !busy) => {
                    busy = !busy;
                    self.prepare_at(run, if busy { PrepareStep::MusicBrainzBusy } else { step })
                        .await?;
                }
            }
        };
        if busy {
            self.prepare_at(run, step).await?;
        }
        Ok(answered)
    }
}

#[cfg(test)]
#[path = "catalog_wait_tests.rs"]
mod tests;
