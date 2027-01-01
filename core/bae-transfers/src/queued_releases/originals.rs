//! A pin that waits for an original which the computer that keeps the library
//! can't read: what the pin's failure says of it, and when the queue tries the
//! pin again.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use bae_util::retry::RetryPolicy;
use coven::{FileReadError, OriginalProblem};

use crate::transfers::TransferError;

/// How long the queue leaves the pins that wait for an original before it
/// tries them again by itself: a minute at first, and up to an hour. Nothing
/// tells this device that the person put a file back on the other computer.
const TRIES: RetryPolicy =
    RetryPolicy::exponential(u32::MAX, Duration::from_secs(60), Duration::from_secs(60 * 60));

/// An original that the computer that keeps the library couldn't read for a
/// pin.
#[derive(Debug, Clone, PartialEq, Eq)]
#[doc(hidden)]
pub struct UnreadOriginal {
    /// The coven file it is the original of.
    pub(super) file: String,
    pub(super) problem: OriginalProblem,
}

impl UnreadOriginal {
    /// The original that work couldn't read, when that is why it failed with
    /// `error`.
    pub(super) fn of(error: &TransferError) -> Option<Self> {
        let TransferError::FileRead { error, .. } = error else { return None };
        match error.as_ref() {
            FileReadError::OriginalUnavailable { id, problem, .. } => {
                Some(Self { file: id.clone(), problem: *problem })
            }
            _ => None,
        }
    }
}

/// When the queue next tries the entries that wait for an original by itself.
#[derive(Default)]
pub(super) struct NextTry {
    /// How many waits were begun since an entry first waited.
    waits: u32,
    /// The wait under way.
    wait: Option<Pin<Box<dyn Future<Output = ()> + Send>>>,
}

impl NextTry {
    /// Take what the worker's look found: whether any entry waits. A wait
    /// begins where none is under way, longer than the last, and the waits
    /// start over once no entry waits.
    pub(super) fn looked(&mut self, waiting: bool, clock: &coven::ClockRef) {
        if !waiting {
            *self = Self::default();
        } else if self.wait.is_none() {
            self.waits = self.waits.saturating_add(1);
            self.wait = Some(clock.deadline(TRIES.drawn_wait(self.waits)));
        }
    }

    /// Resolves as the wait under way ends; never while there is none.
    pub(super) async fn due(&mut self) {
        match &mut self.wait {
            Some(wait) => wait.await,
            None => return std::future::pending().await,
        }
        self.wait = None;
    }
}

#[cfg(test)]
#[path = "originals_tests.rs"]
mod tests;
