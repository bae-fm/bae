//! Work that lost the computer that keeps the library while it ran: whether its
//! entry goes back to the queue, and how long the queue then leaves it.

use std::time::Duration;

use bae_diagnostics::UiErrorCategory;
use bae_store::Store;
use bae_util::retry::RetryPolicy;
use coven::FileReadError;
use tracing::warn;

use crate::transfers::TransferError;

/// How long the queue leaves an entry that lost the computer, when no pass of
/// sync holds the queue.
const TRIES: RetryPolicy =
    RetryPolicy::exponential(u32::MAX, Duration::from_secs(1), Duration::from_secs(30));

/// How many tries in a row lost their answer with no pass to hold the queue.
#[derive(Default)]
pub(super) struct LostAnswers(u32);

impl LostAnswers {
    /// How long the queue leaves an entry whose work failed with `error` before
    /// it looks at it again, or `None` when the failure is another one and the
    /// entry fails. coven runs a pass first, which says whether the computer
    /// answers and holds the queue while it doesn't, so no wait is needed then.
    /// `tried_again` says that the entry waits for an original of the computer.
    pub(super) async fn wait_after(
        &mut self,
        store: &Store,
        error: &TransferError,
        tried_again: bool,
    ) -> Option<Duration> {
        let lost =
            (tried_again && found_no_connection(error)) || lost_the_computer(store, error).await;
        if !lost {
            *self = Self::default();
            return None;
        }
        let held = match store.retry_now().await {
            Ok(answer) => bae_store::network::pass_reached_no_computer(&answer.await),
            Err(error) => {
                warn!("whether the computer answers can't be found out: {error}");
                false
            }
        };
        Some(self.after_pass(held))
    }

    /// The wait after a pass that `held` the queue or didn't: the computer
    /// answered it, or sync is stopped and no pass ran.
    fn after_pass(&mut self, held: bool) -> Duration {
        if held {
            *self = Self::default();
            return Duration::ZERO;
        }
        self.0 = self.0.saturating_add(1);
        TRIES.drawn_wait(self.0)
    }
}

/// Whether a pin failed with `error` because this device isn't connected to the
/// library's storage. The try then says nothing of the original that the pin
/// waits for.
fn found_no_connection(error: &TransferError) -> bool {
    matches!(
        error,
        TransferError::FileRead { error, .. } if matches!(error.as_ref(), FileReadError::NoStorage)
    )
}

/// Whether work that failed with `error` got no answer from the computer that
/// keeps the library.
async fn lost_the_computer(store: &Store, error: &TransferError) -> bool {
    let UiErrorCategory::Storage(failure) = error.category() else { return false };
    if !bae_store::network::computer_gave_no_answer(failure) {
        return false;
    }
    match bae_store::network::library_keeper(store).await {
        Ok(keeper) => keeper.is_a_computer(),
        Err(error) => {
            warn!("whether a computer keeps the library can't be read: {error}");
            false
        }
    }
}

#[cfg(test)]
#[path = "computer_tests.rs"]
mod tests;
