//! The work in flight for each candidate: its extraction, its identify run,
//! and the run that checks its stored answer against its pictures.
//!
//! Each work in flight names the run it is part of: an extraction the run that
//! it feeds. A start for a key and kind cancels the one before it, and what
//! ends a run, or reports for it, names the run, so that it can't touch the
//! work of a later run of the same key.

use super::CandidateRuntime;
use crate::{CandidateKey, IdentifyRunId};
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

impl CandidateWork {
    const ALL: [Self; 3] = [Self::Extraction, Self::Identify, Self::PictureCheck];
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

/// Every key's work in flight, each with the run it is part of.
#[derive(Default)]
pub(super) struct WorkInFlight {
    running: HashMap<(CandidateWork, CandidateKey), (IdentifyRunId, CancellationToken)>,
}

/// Work of one key, each with the run it is part of.
pub(crate) struct KeyWork(Vec<(CandidateWork, IdentifyRunId)>);

impl KeyWork {
    /// What `run` has in flight: itself and the extraction feeding it.
    pub(crate) fn of_run(run: IdentifyRunId) -> Self {
        Self(CandidateWork::ALL.map(|work| (work, run)).to_vec())
    }

    /// The extraction feeding `run`.
    pub(crate) fn extraction_of(run: IdentifyRunId) -> Self {
        Self(vec![(CandidateWork::Extraction, run)])
    }
}

impl CandidateRuntime {
    /// Start `work` of `run` for `key`, cancelling any before it, and hand
    /// `token` to the task `construct` builds.
    /// Cancelling the work cancels `token`, and what else cancels `token` ends
    /// the work too: its owner's close, for a token of an owner's set.
    pub(crate) fn start_work<T>(
        &self,
        work: CandidateWork,
        key: CandidateKey,
        run: IdentifyRunId,
        token: CancellationToken,
        construct: impl FnOnce(CancellationToken) -> T,
    ) -> T {
        let mut state = self.work.lock().expect("candidate work lock poisoned");
        let prior = state.running.insert((work, key), (run, token.clone()));
        drop(state);
        if let Some((_, prior)) = prior {
            prior.cancel();
        }
        construct(token)
    }

    /// Run `emit` only while `run`'s is still `key`'s current `work`,
    /// under the lock a replacement or cancel takes, so work that was
    /// replaced or ended says nothing after that.
    pub(crate) fn while_work_current<R>(
        &self,
        work: CandidateWork,
        key: &CandidateKey,
        run: IdentifyRunId,
        emit: impl FnOnce() -> R,
    ) -> Option<R> {
        let state = self.work.lock().expect("candidate work lock poisoned");
        match state.running.get(&(work, key.clone())) {
            Some((current, _)) if *current == run => Some(emit()),
            _ => None,
        }
    }

    /// Cancel `key`'s `work`, whichever run it is part of.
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

    /// Remove `key`'s `work` only while it is still `run`'s. An error
    /// when a panic poisoned the work lock: a caller that may run during an
    /// unwind reports it instead of panicking again.
    pub(crate) fn release_work(
        &self,
        work: CandidateWork,
        key: &CandidateKey,
        run: IdentifyRunId,
    ) -> Result<(), WorkLockPoisoned> {
        let mut state = match self.work.lock() {
            Ok(state) => state,
            Err(_) => return Err(WorkLockPoisoned),
        };
        let entry = (work, key.clone());
        if state.running.get(&entry).is_some_and(|(current, _)| *current == run) {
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
            CandidateWork::ALL
                .into_iter()
                .filter_map(|work| {
                    let (run, _) = state.running.get(&(work, key.clone()))?;
                    Some((work, *run))
                })
                .collect(),
        )
    }

    /// End what `work` names of `key`'s work, and nothing of another run.
    pub(crate) fn end_work(&self, key: &CandidateKey, work: KeyWork) {
        let ended: Vec<CancellationToken> = {
            let mut state = self.work.lock().expect("candidate work lock poisoned");
            work.0
                .into_iter()
                .filter_map(|(work, run)| {
                    let entry = (work, key.clone());
                    let (current, _) = state.running.get(&entry)?;
                    if *current != run {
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
