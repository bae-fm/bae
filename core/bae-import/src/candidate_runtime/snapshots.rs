//! The candidate runtime's reads of what is in flight: a key's snapshot, every
//! key's, and the import percents' stream.

use super::CandidateRuntime;
#[cfg(any(test, feature = "test-utils"))]
use crate::candidate_standing::{compose, CandidateRuntimeSnapshot};
use crate::CandidateKey;
use std::collections::HashMap;

impl CandidateRuntime {
    /// What is in flight for `key` right now, read from the tables; `None`
    /// when nothing is.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn snapshot(
        &self,
        key: &CandidateKey,
    ) -> Result<Option<CandidateRuntimeSnapshot>, crate::ImportError> {
        let stored = self.tables.load_candidate_runtime(key).await?;
        Ok(compose(key, &stored))
    }

    /// Every key with something in flight right now, read from the tables.
    #[cfg(test)]
    pub(crate) async fn snapshots(
        &self,
    ) -> Result<HashMap<CandidateKey, CandidateRuntimeSnapshot>, crate::ImportError> {
        let stored = self.tables.load_candidate_runtimes().await?;
        Ok(stored
            .iter()
            .filter_map(|(key, stored)| {
                compose(key, stored).map(|snapshot| (key.clone(), snapshot))
            })
            .collect())
    }

    /// Each running import's percent, by key, as its import last reported.
    pub(crate) fn percents(&self) -> HashMap<CandidateKey, u32> {
        self.percents.borrow().clone()
    }

    /// Each key's import percent, now and as it moves.
    pub fn watch_import_percents(&self) -> ImportPercentsWatch {
        ImportPercentsWatch(self.percents.subscribe())
    }
}

/// Each key's import percent, now and as it moves, from the candidate
/// runtime that made it.
pub struct ImportPercentsWatch(tokio::sync::watch::Receiver<HashMap<CandidateKey, u32>>);

impl ImportPercentsWatch {
    /// Each running import's percent now, by key; the value seen from here
    /// on.
    pub fn percents(&mut self) -> HashMap<CandidateKey, u32> {
        self.0.borrow_and_update().clone()
    }

    /// Wait until the percents differ from the ones last seen; an error once
    /// the runtime is gone.
    pub async fn changed(&mut self) -> Result<(), tokio::sync::watch::error::RecvError> {
        self.0.changed().await
    }

    /// Wait until the percents satisfy `done`; an error once the runtime is
    /// gone.
    #[cfg(test)]
    pub(crate) async fn wait_for(
        &mut self,
        done: impl FnMut(&HashMap<CandidateKey, u32>) -> bool,
    ) -> Result<(), tokio::sync::watch::error::RecvError> {
        self.0.wait_for(done).await.map(drop)
    }
}

#[cfg(test)]
#[path = "snapshots_tests.rs"]
mod tests;
