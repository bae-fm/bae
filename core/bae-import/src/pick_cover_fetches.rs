//! The fetches of picks' covers that this process is running. An import waits
//! for one of these alone. A fetch that stops without storing how it ended
//! leaves its record to fetch with nothing running it, and an import then goes
//! ahead with the cover the draft has; the next library to open fetches it.

use crate::tables::PickCoverFetch;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

/// The running fetches. Clones share the one set.
#[derive(Debug, Clone, Default)]
pub(crate) struct PickCoverFetches {
    running: Arc<Mutex<Running>>,
}

#[derive(Debug, Default)]
struct Running {
    /// Whether the fetches that a closed library left are running. Until
    /// they are, a stored record to fetch counts as running.
    resumed: bool,
    fetch_ids: HashSet<String>,
}

impl PickCoverFetches {
    /// `fetch`, running until what this returns is dropped. Called where the
    /// fetch's record is stored, under the folder-state commit lock, so that
    /// no import sees the record without its fetch running.
    pub(crate) fn run(&self, fetch: PickCoverFetch) -> RunningPickCover {
        self.lock().fetch_ids.insert(fetch.pick.fetch_id.clone());
        self.running(fetch)
    }

    /// Run the fetches a closed library `left` to run, and from now on count
    /// as running those alone that are. One that already runs is not run
    /// again.
    pub(crate) fn resume(&self, left: Vec<PickCoverFetch>) -> Vec<RunningPickCover> {
        let mut running = self.lock();
        running.resumed = true;
        left.into_iter()
            .filter(|fetch| running.fetch_ids.insert(fetch.pick.fetch_id.clone()))
            .map(|fetch| self.running(fetch))
            .collect()
    }

    pub(crate) fn is_running(&self, fetch_id: &str) -> bool {
        let running = self.lock();
        !running.resumed || running.fetch_ids.contains(fetch_id)
    }

    fn running(&self, fetch: PickCoverFetch) -> RunningPickCover {
        RunningPickCover { fetch, setting_may_import: true, fetches: self.clone() }
    }

    fn lock(&self) -> MutexGuard<'_, Running> {
        self.running.lock().expect("the running pick cover fetches' lock is poisoned")
    }
}

/// One running fetch, which stops running when this is dropped.
#[derive(Debug)]
pub(crate) struct RunningPickCover {
    pub(crate) fetch: PickCoverFetch,
    /// Whether "Import automatically when identified" may import the
    /// candidate when this fetch ends.
    pub(crate) setting_may_import: bool,
    fetches: PickCoverFetches,
}

impl Drop for RunningPickCover {
    fn drop(&mut self) {
        self.fetches.lock().fetch_ids.remove(&self.fetch.pick.fetch_id);
    }
}
