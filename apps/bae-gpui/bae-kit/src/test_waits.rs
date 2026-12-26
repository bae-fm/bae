//! The upper bound on what a test over the real core waits for.

use std::{future::Future, time::Duration};

use gpui::{BackgroundExecutor, FutureExt};

/// How long one wait of a test lasts before the test fails. bae's GPUI patch removes the
/// executor's own limit on a parked test, so without this one a wait that never ends lasts until
/// the test target's limit, which names no event.
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// Awaits `event`, and fails the test naming it as `name` when it has not come within 30 seconds.
pub async fn arrived<F: Future>(executor: &BackgroundExecutor, name: &str, event: F) -> F::Output {
    // The dispatcher's clock advances with real time while a test parks, so a timer on it ends a
    // wait that nothing else wakes.
    let limited = event.with_timeout(WAIT_LIMIT, executor);
    let Ok(output) = limited.await else { panic!("{name} did not come within {WAIT_LIMIT:?}") };
    output
}
