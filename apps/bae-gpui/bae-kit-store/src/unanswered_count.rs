//! What a session asked core for and hasn't received, which a test's settle
//! waits for. Debug builds count it. In a build without debug assertions the
//! types here are empty and count nothing.

use std::future::Future;
#[cfg(debug_assertions)]
use std::{cell::Cell, future::poll_fn, pin::pin};

#[cfg(debug_assertions)]
use crate::recorded::Recorded;

/// The outstanding first answers, changed requests and commands of one session.
#[derive(Clone)]
pub struct UnansweredCount {
    #[cfg(debug_assertions)]
    count: Recorded<usize>,
}

#[cfg_attr(
    not(debug_assertions),
    expect(
        clippy::derivable_impls,
        reason = "only a build without debug assertions can derive this, where the count is empty"
    )
)]
impl Default for UnansweredCount {
    fn default() -> Self {
        Self {
            #[cfg(debug_assertions)]
            count: Recorded::new(0),
        }
    }
}

impl UnansweredCount {
    #[cfg(debug_assertions)]
    pub fn value(&self) -> usize {
        self.snapshot().1
    }

    #[cfg(debug_assertions)]
    pub fn snapshot(&self) -> (u64, usize) {
        self.count.snapshot()
    }

    #[cfg(debug_assertions)]
    pub async fn changed_since(&self, revision: u64) -> (u64, usize) {
        self.count.changed_since(revision).await
    }

    /// An answer that counts from now until the returned value drops.
    pub fn begin(&self) -> PendingAnswer {
        #[cfg(debug_assertions)]
        self.count.change(|count| *count += 1);
        PendingAnswer {
            #[cfg(debug_assertions)]
            count: self.count.clone(),
        }
    }

    /// A command that counts from now until it ends.
    pub fn command(&self) -> UnansweredCommand {
        UnansweredCommand {
            #[cfg(debug_assertions)]
            count: self.clone(),
            #[cfg(debug_assertions)]
            counted: Some(self.begin()),
        }
    }
}

/// The operation stops counting when it finishes or its owner abandons it.
/// Callers end it with `drop`, so it implements `Drop` in each build.
pub struct PendingAnswer {
    #[cfg(debug_assertions)]
    count: Recorded<usize>,
}

impl Drop for PendingAnswer {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        self.count.change(|count| *count -= 1);
    }
}

#[cfg(debug_assertions)]
thread_local! {
    /// Whether the work polled now waits for an answer ([`await_answer`]).
    static AWAITS_ANSWER: Cell<bool> = const { Cell::new(false) };
}

/// Awaits `answer`, which a test gives: a fake core's answer to a call, a
/// list's answers or the person's. A command that awaits it through
/// [`UnansweredCommand::run`] doesn't count meanwhile, since a settle has to
/// hand the answer on for the command to end.
pub async fn await_answer<F: Future>(answer: F) -> F::Output {
    #[cfg(debug_assertions)]
    let answer = marking_waits(answer);
    answer.await
}

/// Awaits `answer` and tells the command that polls it when it waits.
#[cfg(debug_assertions)]
async fn marking_waits<F: Future>(answer: F) -> F::Output {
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
/// ([`await_answer`]). Callers end it with `drop`, so it implements `Drop` in
/// each build.
pub struct UnansweredCommand {
    #[cfg(debug_assertions)]
    count: UnansweredCount,
    /// Absent while the command waits for an answer.
    #[cfg(debug_assertions)]
    counted: Option<PendingAnswer>,
}

impl Drop for UnansweredCommand {
    /// Empty: in a build that counts, `counted` drops after this and lowers
    /// the count.
    fn drop(&mut self) {}
}

impl UnansweredCommand {
    /// Runs `work` as this command. A task that `work` spawns is no part of
    /// the command.
    pub async fn run<F: Future>(&mut self, work: F) -> F::Output {
        #[cfg(debug_assertions)]
        let work = self.counting(work);
        work.await
    }

    /// Awaits `work` and counts the command except while `work` waits for an
    /// answer.
    #[cfg(debug_assertions)]
    async fn counting<F: Future>(&mut self, work: F) -> F::Output {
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

    #[cfg(debug_assertions)]
    fn set_waiting(&mut self, waiting: bool) {
        if waiting {
            self.counted = None;
        } else if self.counted.is_none() {
            self.counted = Some(self.count.begin());
        }
    }
}
