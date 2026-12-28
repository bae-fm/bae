//! Which calls wait for a provider's answer, and which work a row of refusals
//! of everyone keeps waiting.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use tokio::sync::watch;

use super::{CallWork, RowChange};

/// The calls waiting for the provider's answer, and whether a row of refusals
/// of everyone stands: what a [`Calling`] shares with its limiter.
pub(super) struct Callers {
    state: Mutex<CallersState>,
    /// The work each row of refusals keeps waiting: each work with a call
    /// counted while a row stands, and none otherwise.
    held_up: watch::Sender<BTreeSet<CallWork>>,
}

#[derive(Default)]
struct CallersState {
    /// How many calls of each work are counted, and of no work.
    calls: BTreeMap<Option<CallWork>, usize>,
    row_stands: bool,
}

impl Callers {
    pub(super) fn new() -> Self {
        Self { state: Mutex::default(), held_up: watch::Sender::new(BTreeSet::new()) }
    }

    /// Nothing done under the lock panics, so a poisoned lock says nothing.
    fn lock(&self) -> std::sync::MutexGuard<'_, CallersState> {
        self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether any call waits for the provider's answer.
    pub(super) fn any(&self) -> bool {
        !self.lock().calls.is_empty()
    }

    fn join(&self, work: Option<CallWork>) {
        let mut state = self.lock();
        *state.calls.entry(work).or_insert(0) += 1;
        self.publish(&state);
    }

    fn leave(&self, work: Option<CallWork>) {
        let mut state = self.lock();
        if let Some(calls) = state.calls.get_mut(&work) {
            *calls -= 1;
            if *calls == 0 {
                state.calls.remove(&work);
            }
        }
        self.publish(&state);
    }

    pub(super) fn set_row_stands(&self, row_stands: bool) {
        let mut state = self.lock();
        state.row_stands = row_stands;
        self.publish(&state);
    }

    /// Publish which work is kept waiting. Called under the lock, so what is
    /// published follows the bookkeeping in order.
    fn publish(&self, state: &CallersState) {
        let held_up: BTreeSet<CallWork> = if state.row_stands {
            state.calls.keys().copied().flatten().collect()
        } else {
            BTreeSet::new()
        };
        self.held_up.send_if_modified(|published| {
            let changed = *published != held_up;
            *published = held_up;
            changed
        });
    }

    pub(super) async fn held_up(&self, work: CallWork, waiting: bool) {
        self.held_up
            .subscribe()
            .wait_for(|held_up| held_up.contains(&work) == waiting)
            .await
            .expect("the callers, borrowed here, keep the sender");
    }

    #[cfg(test)]
    pub(super) fn held_up_now(&self) -> BTreeSet<CallWork> {
        self.held_up.borrow().clone()
    }
}

/// A call waiting for the provider's answer, from
/// [`RateLimiter::calling`](super::RateLimiter::calling).
#[must_use = "the call counts as waiting only while this is held"]
pub struct Calling<'a> {
    callers: &'a Callers,
    work: Option<CallWork>,
    /// The row of refusals found with nobody left asking as this call began.
    abandoned: Option<RowChange>,
}

impl<'a> Calling<'a> {
    pub(super) fn join(
        callers: &'a Callers,
        work: Option<CallWork>,
        abandoned: Option<RowChange>,
    ) -> Self {
        callers.join(work);
        Self { callers, work, abandoned }
    }

    /// The row of refusals this call found over, nobody having been left to
    /// hear its end.
    pub fn abandoned(&self) -> Option<RowChange> {
        self.abandoned
    }
}

impl Drop for Calling<'_> {
    fn drop(&mut self) {
        self.callers.leave(self.work);
    }
}
