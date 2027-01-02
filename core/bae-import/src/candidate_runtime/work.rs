//! The work in flight for each candidate: its extraction, its identify run,
//! and the run that checks its stored answer against its pictures.
//!
//! Each start for a key and kind gets a fresh generation and cancels the one
//! before it; a finishing task releases its own entry only while its
//! generation is still current, so a cancelled task on its way out cannot
//! evict its successor.

use super::CandidateRuntime;
use crate::CandidateKey;
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;

/// What kind of work a candidate has in flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CandidateWork {
    Extraction,
    Identify,
    /// The run that checks a stored answer against the folder's pictures,
    /// which nothing shows as identifying.
    PictureCheck,
}

/// The work lock is poisoned: a panic left the work in flight partway
/// through a change.
#[derive(Debug)]
pub(crate) struct WorkLockPoisoned;

impl std::fmt::Display for WorkLockPoisoned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the candidate work lock is poisoned")
    }
}

bae_diagnostics::kind_only_error!(name WorkLockPoisoned);

/// Every key's work in flight and the counter that hands out generations,
/// under one lock so a generation and its entry advance together.
#[derive(Default)]
pub(super) struct WorkInFlight {
    running: HashMap<(CandidateWork, CandidateKey), (u64, CancellationToken)>,
    next_generation: u64,
}

/// One key's work in flight when it was read, each with its generation.
pub(crate) struct KeyWork(Vec<(CandidateWork, u64)>);

impl CandidateRuntime {
    /// Start `work` for `key` with a fresh generation, cancelling any before
    /// it, and hand `token` and the generation to the task `construct` builds.
    /// Cancelling the work cancels `token`, and what else cancels `token` ends
    /// the work too: its owner's close, for a token of an owner's set.
    pub(crate) fn start_work<T>(
        &self,
        work: CandidateWork,
        key: CandidateKey,
        token: CancellationToken,
        construct: impl FnOnce(CancellationToken, u64) -> T,
    ) -> T {
        let mut state = self.work.lock().expect("candidate work lock poisoned");
        let generation = state.next_generation;
        state.next_generation += 1;
        let prior = state.running.insert((work, key), (generation, token.clone()));
        drop(state);
        if let Some((_, prior)) = prior {
            prior.cancel();
        }
        construct(token, generation)
    }

    /// Run `emit` only while `generation` is still `key`'s current `work`,
    /// under the lock a replacement or cancel takes, so work that was
    /// replaced or ended says nothing after that.
    pub(crate) fn while_work_current<R>(
        &self,
        work: CandidateWork,
        key: &CandidateKey,
        generation: u64,
        emit: impl FnOnce() -> R,
    ) -> Option<R> {
        let state = self.work.lock().expect("candidate work lock poisoned");
        match state.running.get(&(work, key.clone())) {
            Some((current, _)) if *current == generation => Some(emit()),
            _ => None,
        }
    }

    /// Cancel `key`'s `work`.
    pub(crate) fn cancel_work(&self, work: CandidateWork, key: &CandidateKey) {
        let entry = self
            .work
            .lock()
            .expect("candidate work lock poisoned")
            .running
            .remove(&(work, key.clone()));
        if let Some((_, token)) = entry {
            token.cancel();
        }
    }

    /// Remove `key`'s `work` only while it is still `generation`. An error
    /// when a panic poisoned the work lock: a caller that may run during an
    /// unwind reports it instead of panicking again.
    pub(crate) fn release_work(
        &self,
        work: CandidateWork,
        key: &CandidateKey,
        generation: u64,
    ) -> Result<(), WorkLockPoisoned> {
        let mut state = match self.work.lock() {
            Ok(state) => state,
            Err(_) => return Err(WorkLockPoisoned),
        };
        let entry = (work, key.clone());
        if state.running.get(&entry).is_some_and(|(current, _)| *current == generation) {
            state.running.remove(&entry);
        }
        Ok(())
    }

    /// Poison the work lock, as a panic in work emitted under it would.
    #[cfg(test)]
    pub(super) fn poison_work_lock(&self) {
        let work = self.work.clone();
        #[expect(
            clippy::disallowed_methods,
            reason = "the test poisons a lock with a panic and joins the thread"
        )]
        let poisoner = std::thread::spawn(move || {
            let _held = work.lock().expect("the work lock is not yet poisoned");
            panic!("poison the work lock");
        });
        assert!(poisoner.join().is_err());
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) fn is_working(&self, work: CandidateWork, key: &CandidateKey) -> bool {
        self.work
            .lock()
            .expect("candidate work lock poisoned")
            .running
            .contains_key(&(work, key.clone()))
    }

    /// Every key with `work` in flight.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) fn working_keys(&self, work: CandidateWork) -> Vec<CandidateKey> {
        self.work
            .lock()
            .expect("candidate work lock poisoned")
            .running
            .keys()
            .filter(|(kind, _)| *kind == work)
            .map(|(_, key)| key.clone())
            .collect()
    }

    /// The work in flight for `key`, for [`Self::end_work`].
    pub(crate) fn work_in_flight(&self, key: &CandidateKey) -> KeyWork {
        let state = self.work.lock().expect("candidate work lock poisoned");
        KeyWork(
            [CandidateWork::Extraction, CandidateWork::Identify, CandidateWork::PictureCheck]
                .into_iter()
                .filter_map(|work| {
                    let (generation, _) = state.running.get(&(work, key.clone()))?;
                    Some((work, *generation))
                })
                .collect(),
        )
    }

    /// End what `work` names of `key`'s work, and nothing that started since.
    pub(crate) fn end_work(&self, key: &CandidateKey, work: KeyWork) {
        let ended: Vec<CancellationToken> = {
            let mut state = self.work.lock().expect("candidate work lock poisoned");
            work.0
                .into_iter()
                .filter_map(|(work, generation)| {
                    let entry = (work, key.clone());
                    let (current, _) = state.running.get(&entry)?;
                    if *current != generation {
                        return None;
                    }
                    state.running.remove(&entry).map(|(_, token)| token)
                })
                .collect()
        };
        for token in ended {
            token.cancel();
        }
    }
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod tests;
