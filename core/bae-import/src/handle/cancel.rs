//! Cancelling a queued or running import.

use super::*;
use crate::tables::ImportCancel;

impl ImportServiceHandle {
    /// Cancel the waiting or running import of `candidate_key`, leaving the
    /// candidate as it stood before the import was asked for. An import already
    /// writing its release finishes, and that is the error. A cancel that
    /// can't be written fails, and the import goes on. Dropping the caller
    /// undoes nothing.
    pub async fn cancel_import(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        let (this, candidate_key) = (self.clone(), candidate_key.clone());
        self.committed(async move {
            match this.runtime.cancel_import(&candidate_key).await? {
                ImportCancel::NotImporting => Ok(()),
                ImportCancel::Cancelled { import_id } => {
                    this.import_cancelled(candidate_key, import_id);
                    Ok(())
                }
                ImportCancel::Writing => Err(crate::ImportError::ImportWriting),
            }
        })
        .await
    }

    /// Cancel every import that has not begun writing its release, in one
    /// write. When that can't be written the cancel fails, and each of them
    /// goes on. Dropping the caller undoes nothing.
    pub async fn cancel_all_imports(&self) -> Result<(), crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            for (candidate_key, import_id) in this.runtime.cancel_every_import().await? {
                this.import_cancelled(candidate_key, import_id);
            }
            Ok(())
        })
        .await
    }

    /// Announce that a cancel ended `import_id`, and drop its work where the
    /// worker runs it.
    fn import_cancelled(&self, candidate_key: crate::CandidateKey, import_id: String) {
        info!("Import of {candidate_key} was cancelled");
        self.services.import_cancels.drop_work(&import_id);
        self.services.event_tx.send(ImportEvent::ImportProgress {
            candidate_key,
            progress: ImportProgress::Cancelled { import_id },
        });
    }

    /// Hold every import that reaches `point` from now on, until the returned
    /// hold is released.
    #[cfg(test)]
    pub(crate) fn hold_imports(
        &self,
        point: crate::import_cancel::HoldPoint,
    ) -> crate::import_cancel::HeldImports {
        self.services.import_cancels.hold(point)
    }
}

#[cfg(test)]
#[path = "cancel_tests.rs"]
mod tests;
