//! How far running work has got, from 0 to 1, by the key of what each run
//! works on, for the rings that follow it. A key has a share while a run at
//! it has reported one and goes on.

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::Arc;

use tokio::sync::watch;

/// Which run's share a key shows while several runs at it have one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShownRun {
    /// The run that started last.
    LastStarted,
    /// The run that has come furthest.
    Furthest,
}

/// The shares of the runs that have reported one.
struct Held<K> {
    /// How many runs have started, which numbers each in the order they did.
    started: u64,
    runs: HashMap<K, BTreeMap<u64, f64>>,
}

impl<K: Eq + Hash> Held<K> {
    fn shown(&self, key: &K, shown: ShownRun) -> Option<f64> {
        let runs = self.runs.get(key)?;
        match shown {
            ShownRun::LastStarted => runs.last_key_value().map(|(_, share)| *share),
            ShownRun::Furthest => runs.values().copied().reduce(f64::max),
        }
    }
}

/// Keeps the share of each running run of one kind of work. Clones share the
/// runs.
#[derive(Clone)]
pub struct RunningShares<K> {
    held: Arc<watch::Sender<Held<K>>>,
    shown: ShownRun,
}

impl<K: Clone + Eq + Hash> RunningShares<K> {
    pub fn new(shown: ShownRun) -> Self {
        let held = Held { started: 0, runs: HashMap::new() };
        Self { held: Arc::new(watch::Sender::new(held)), shown }
    }

    /// A run at `key`, which has no share until it reports one and whose
    /// share goes once it is dropped.
    pub fn run(&self, key: K) -> RunningShare<K> {
        let mut run = 0;
        // Numbering a run changes no share, so it wakes no watch.
        self.held.send_if_modified(|held| {
            held.started += 1;
            run = held.started;
            false
        });
        RunningShare { key, run, held: self.held.clone() }
    }

    /// The shares of every key, now and as they move.
    pub fn watch(&self) -> SharesWatch<K> {
        SharesWatch { held: self.held.subscribe(), shown: self.shown }
    }

    /// The share of `key`, now and as it moves.
    pub fn watch_key(&self, key: K) -> ShareWatch<K> {
        ShareWatch { key, shares: self.watch() }
    }
}

/// One run of the work. It reports how far it has got, and its share goes
/// once it is dropped.
pub struct RunningShare<K: Eq + Hash> {
    key: K,
    run: u64,
    held: Arc<watch::Sender<Held<K>>>,
}

impl<K: Clone + Eq + Hash> RunningShare<K> {
    /// The run has got `share` of the way. A total that is rounded, or one a
    /// server stated short, can put a run past 1, which reads as 1.
    pub fn reached(&self, share: f64) {
        let share = share.clamp(0.0, 1.0);
        self.held.send_if_modified(|held| {
            held.runs.entry(self.key.clone()).or_default().insert(self.run, share) != Some(share)
        });
    }
}

impl<K: Eq + Hash> Drop for RunningShare<K> {
    fn drop(&mut self) {
        self.held.send_if_modified(|held| {
            let Some(runs) = held.runs.get_mut(&self.key) else {
                return false;
            };
            let removed = runs.remove(&self.run).is_some();
            if runs.is_empty() {
                held.runs.remove(&self.key);
            }
            removed
        });
    }
}

/// The shares of every key, from the registry that made it.
pub struct SharesWatch<K> {
    held: watch::Receiver<Held<K>>,
    shown: ShownRun,
}

impl<K: Clone + Eq + Hash> SharesWatch<K> {
    /// The share of each key that has one; the value seen from here on.
    pub fn shares(&mut self) -> HashMap<K, f64> {
        let held = self.held.borrow_and_update();
        held.runs
            .keys()
            .filter_map(|key| Some((key.clone(), held.shown(key, self.shown)?)))
            .collect()
    }

    /// Wait until some run's share moves or goes; an error once the registry
    /// and each of its runs are gone.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.held.changed().await
    }
}

/// The share of one key, from the registry that made it.
pub struct ShareWatch<K> {
    key: K,
    shares: SharesWatch<K>,
}

impl<K: Clone + Eq + Hash> ShareWatch<K> {
    /// The key's share, `None` while it has none; the value seen from here
    /// on.
    pub fn share(&mut self) -> Option<f64> {
        let held = self.shares.held.borrow_and_update();
        held.shown(&self.key, self.shares.shown)
    }

    /// Wait until some run's share moves or goes, at this key or another; an
    /// error once the registry and each of its runs are gone.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.shares.changed().await
    }
}

#[cfg(test)]
#[path = "running_shares_tests.rs"]
mod tests;
