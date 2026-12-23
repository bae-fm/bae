//! What a session asked core for and hasn't received, which a test's settle
//! waits for.

use std::{
    cell::Cell,
    future::{poll_fn, Future},
    pin::pin,
};

use crate::recorded::Recorded;

#[derive(Clone, Copy, Default)]
struct Unanswered {
    answers: usize,
    commands: usize,
}

impl Unanswered {
    fn total(self) -> usize {
        self.answers + self.commands
    }
}

/// The outstanding first answers, changed requests and commands of one session.
#[derive(Clone)]
pub struct UnansweredCount(Recorded<Unanswered>);

impl Default for UnansweredCount {
    fn default() -> Self {
        Self(Recorded::new(Unanswered::default()))
    }
}

impl UnansweredCount {
    pub fn value(&self) -> usize {
        self.snapshot().1
    }

    /// The commands that run in the app now, each also counted in
    /// [`value`](Self::value).
    pub fn commands_running(&self) -> usize {
        self.0.snapshot().1.commands
    }

    pub fn snapshot(&self) -> (u64, usize) {
        let (revision, unanswered) = self.0.snapshot();
        (revision, unanswered.total())
    }

    pub async fn changed_since(&self, revision: u64) -> (u64, usize) {
        let (revision, unanswered) = self.0.changed_since(revision).await;
        (revision, unanswered.total())
    }

    /// An answer that counts from now until the returned value drops.
    pub fn begin(&self) -> PendingAnswer {
        self.0.change(|count| count.answers += 1);
        PendingAnswer(self.0.clone())
    }

    /// A command that counts from now until the returned value drops.
    pub fn command(&self) -> UnansweredCommand {
        self.0.change(|count| count.commands += 1);
        UnansweredCommand { count: self.0.clone(), waiting: false }
    }
}

/// The operation stops counting when it finishes or its owner abandons it.
pub struct PendingAnswer(Recorded<Unanswered>);

impl Drop for PendingAnswer {
    fn drop(&mut self) {
        self.0.change(|count| count.answers -= 1);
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
    count: Recorded<Unanswered>,
    waiting: bool,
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
        if self.waiting != waiting {
            self.waiting = waiting;
            self.count.change(|count| {
                if waiting {
                    count.commands -= 1;
                } else {
                    count.commands += 1;
                }
            });
        }
    }
}

impl Drop for UnansweredCommand {
    fn drop(&mut self) {
        if !self.waiting {
            self.count.change(|count| count.commands -= 1);
        }
    }
}
