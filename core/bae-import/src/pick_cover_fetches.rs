//! The fetches of picks' covers that this process is running. An import waits
//! for one of these alone. A fetch that stops without storing how it ended
//! leaves its record to fetch with nothing running it, and an import then goes
//! ahead with the cover the draft has; the next library to open fetches it.

use crate::tables::PickCoverFetch;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::watch;

/// The running fetches. Clones share the one set.
#[derive(Debug, Clone)]
pub(crate) struct PickCoverFetches {
    running: Arc<watch::Sender<Running>>,
}

#[derive(Debug, Default)]
struct Running {
    /// Whether the fetches that a closed library left are running. Until
    /// they are, a stored record to fetch counts as running.
    resumed: bool,
    fetch_ids: HashSet<String>,
    /// How many fetches have waited for one they replaced, which a test
    /// waits on.
    #[cfg(test)]
    waited: usize,
}

impl PickCoverFetches {
    pub(crate) fn new() -> Self {
        Self { running: Arc::new(watch::Sender::new(Running::default())) }
    }

    /// `fetch`, running until what this returns is dropped. Called where the
    /// fetch's record is stored, under the folder-state commit lock, so that
    /// no import sees the record without its fetch running.
    pub(crate) fn run(&self, fetch: PickCoverFetch) -> RunningPickCover {
        self.running.send_modify(|running| {
            running.fetch_ids.insert(fetch.pick.fetch_id.clone());
        });
        self.running(fetch)
    }

    /// Run the fetches a closed library `left` to run, and from now on count
    /// as running those alone that are. One that already runs is not run
    /// again.
    pub(crate) fn resume(&self, mut left: Vec<PickCoverFetch>) -> Vec<RunningPickCover> {
        self.running.send_modify(|running| {
            running.resumed = true;
            left.retain(|fetch| running.fetch_ids.insert(fetch.pick.fetch_id.clone()));
        });
        left.into_iter().map(|fetch| self.running(fetch)).collect()
    }

    pub(crate) fn is_running(&self, fetch_id: &str) -> bool {
        let running = self.running.borrow();
        !running.resumed || running.fetch_ids.contains(fetch_id)
    }

    /// Resolves once none of `fetch_ids` is running.
    pub(crate) async fn ended(&self, fetch_ids: &[&str]) {
        let mut changes = self.running.subscribe();
        let ended = |running: &Running| fetch_ids.iter().all(|id| !running.fetch_ids.contains(*id));
        #[cfg(test)]
        if !ended(&changes.borrow()) {
            self.running.send_modify(|running| running.waited += 1);
        }
        changes
            .wait_for(ended)
            .await
            .expect("this holds the sender of the running pick cover fetches");
    }

    /// Resolves once `count` fetches have waited for one they replaced.
    #[cfg(test)]
    pub(crate) async fn waited_reaches(&self, count: usize) {
        self.running
            .subscribe()
            .wait_for(|running| running.waited >= count)
            .await
            .expect("this holds the sender of the running pick cover fetches");
    }

    fn running(&self, fetch: PickCoverFetch) -> RunningPickCover {
        RunningPickCover { fetch, setting_may_import: true, running: self.running.clone() }
    }
}

/// One running fetch, which stops running when this is dropped.
#[derive(Debug)]
pub(crate) struct RunningPickCover {
    fetch: PickCoverFetch,
    setting_may_import: bool,
    running: Arc<watch::Sender<Running>>,
}

impl RunningPickCover {
    pub(crate) fn fetch(&self) -> &PickCoverFetch {
        &self.fetch
    }

    /// Whether "Import automatically when identified" may import the
    /// candidate when this fetch ends.
    pub(crate) fn setting_may_import(&self) -> bool {
        self.setting_may_import
    }

    /// Leave the candidate where the setting would import it when this fetch
    /// ends.
    pub(crate) fn keep_setting_from_importing(&mut self) {
        self.setting_may_import = false;
    }
}

impl Drop for RunningPickCover {
    fn drop(&mut self) {
        self.running.send_modify(|running| {
            running.fetch_ids.remove(&self.fetch.pick.fetch_id);
        });
    }
}
