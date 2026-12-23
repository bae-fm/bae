//! What a session asked core for and hasn't received, which a test's settle
//! waits for.

use std::{
    cell::Cell,
    future::{poll_fn, Future},
    pin::pin,
};

use crate::recorded::Recorded;

/// The outstanding first answers, changed requests and commands of one session.
#[derive(Clone)]
pub struct UnansweredCount(Recorded<usize>);

impl Default for UnansweredCount {
    fn default() -> Self {
        Self(Recorded::new(0))
    }
}

impl UnansweredCount {
    pub fn value(&self) -> usize {
        self.snapshot().1
    }

    pub fn snapshot(&self) -> (u64, usize) {
        self.0.snapshot()
    }

    pub async fn changed_since(&self, revision: u64) -> (u64, usize) {
        self.0.changed_since(revision).await
    }

    /// An answer that counts from now until the returned value drops.
    pub fn begin(&self) -> PendingAnswer {
        self.0.change(|count| *count += 1);
        PendingAnswer(self.0.clone())
    }

    /// A command that counts from now until it ends.
    pub fn command(&self) -> UnansweredCommand {
        UnansweredCommand { count: self.clone(), counted: Some(self.begin()) }
    }
}

/// The operation stops counting when it finishes or its owner abandons it.
pub struct PendingAnswer(Recorded<usize>);

impl Drop for PendingAnswer {
    fn drop(&mut self) {
        self.0.change(|count| *count -= 1);
    }
}

thread_local! {
    /// Whether the work polled now waits for an answer ([`await_answer`]).
    static AWAITS_ANSWER: Cell<bool> = const { Cell::new(false) };
}

/// Awaits `answer`, which a test gives: a fake core's answer to a call, a
/// list's answers or the person's. A command that awaits it through
/// [`UnansweredCommand::run`] doesn't count meanwhile, since a settle has to
/// hand the answer on for the command to end.
pub async fn await_answer<F: Future>(answer: F) -> F::Output {
    let mut answer = pin!(answer);
    poll_fn(|cx| {
        let polled = answer.as_mut().poll(cx);
        if polled.is_pending() {
            AWAITS_ANSWER.set(true);
        }
        polled
    })
    .await
}

/// A command the app sends core, such as a cast or a sheet's save. It counts
/// from the press until it ends, except while its work waits for an answer
/// ([`await_answer`]).
pub struct UnansweredCommand {
    count: UnansweredCount,
    /// Absent while the command waits for an answer.
    counted: Option<PendingAnswer>,
}

impl UnansweredCommand {
    /// Runs `work` as this command. A task that `work` spawns is no part of
    /// the command.
    pub async fn run<F: Future>(&mut self, work: F) -> F::Output {
        let mut work = pin!(work);
        poll_fn(|cx| {
            // A command that runs inside another's work waits with it.
            let outer = AWAITS_ANSWER.replace(false);
            let polled = work.as_mut().poll(cx);
            let waiting = polled.is_pending() && AWAITS_ANSWER.get();
            AWAITS_ANSWER.set(outer || waiting);
            self.set_waiting(waiting);
            polled
        })
        .await
    }

    fn set_waiting(&mut self, waiting: bool) {
        if waiting {
            self.counted = None;
        } else if self.counted.is_none() {
            self.counted = Some(self.count.begin());
        }
    }
}
