//! Work that lost the computer that keeps the library while it ran: whether its
//! entry goes back to the queue, and how long the queue then leaves it.

use std::time::Duration;

use bae_diagnostics::UiErrorCategory;
use bae_store::Store;
use bae_util::retry::RetryPolicy;
use tracing::warn;

use crate::transfers::TransferError;

/// How far an entry's work has got, as a number that grows while it goes on.
pub trait Reached {
    fn reached(&self) -> u64;
}

impl Reached for crate::DownloadTransfer {
    /// The bytes that are on this device.
    fn reached(&self) -> u64 {
        match self {
            Self::Pin(progress) => progress.bytes_done,
            Self::MoveToThisDevice(progress) => progress.bytes_done,
        }
    }
}

impl Reached for u8 {
    /// The percentage of the work that is done.
    fn reached(&self) -> u64 {
        u64::from(*self)
    }
}

/// How often an entry is tried while the computer answers sync and no try gets
/// further than the ones before it.
const TRIES: RetryPolicy =
    RetryPolicy::exponential(6, Duration::from_secs(1), Duration::from_secs(30));

/// The tries in a row that lost their answer although the computer answers.
#[derive(Default)]
pub(super) struct LostAnswers {
    release_id: String,
    tries: u32,
    /// The furthest that one of them got. Each try counts the bytes that an
    /// earlier one left on this device, so it got further only when it passes
    /// this.
    furthest: u64,
}

impl LostAnswers {
    /// How long the queue leaves `release_id`'s entry, whose work failed with
    /// `error`, before it looks at it again, or `None` when the entry fails.
    /// coven runs a pass first, which says whether the computer answers and
    /// holds the queue while it doesn't; no wait is needed then. `reached` is
    /// how far the work got.
    pub(super) async fn wait_after(
        &mut self,
        store: &Store,
        release_id: &str,
        reached: u64,
        error: &TransferError,
    ) -> Option<Duration> {
        if !lost_the_computer(store, error).await {
            return None;
        }
        let outcome = match store.retry_now().await {
            Ok(answer) => answer.await,
            Err(error) => {
                warn!("whether the computer answers can't be found out: {error}");
                return None;
            }
        };
        self.after_pass(release_id, reached, &outcome)
    }

    fn after_pass(
        &mut self,
        release_id: &str,
        reached: u64,
        outcome: &coven::RetryOutcome,
    ) -> Option<Duration> {
        if matches!(outcome, coven::RetryOutcome::NotSyncing) {
            // No pass will say that the computer is back.
            return None;
        }
        if bae_store::network::pass_reached_no_computer(outcome) {
            *self = Self::default();
            return Some(Duration::ZERO);
        }
        if reached > self.furthest || self.release_id != release_id {
            *self = Self { release_id: release_id.to_string(), tries: 0, furthest: reached };
        }
        self.tries += 1;
        if self.tries == TRIES.attempts() {
            // The person's Retry has each try again.
            *self = Self::default();
            return None;
        }
        Some(TRIES.drawn_wait(self.tries))
    }
}

/// Whether work that failed with `error` got no answer from the computer that
/// keeps the library.
async fn lost_the_computer(store: &Store, error: &TransferError) -> bool {
    let UiErrorCategory::Storage(failure) = error.category() else { return false };
    if !bae_store::network::computer_gave_no_answer(failure) {
        return false;
    }
    match bae_store::network::kept_by_a_computer(store).await {
        Ok(kept) => kept,
        Err(error) => {
            warn!("whether a computer keeps the library can't be read: {error}");
            false
        }
    }
}

#[cfg(test)]
#[path = "computer_tests.rs"]
mod tests;
