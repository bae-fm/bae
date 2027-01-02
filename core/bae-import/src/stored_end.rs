//! Storing that work ended.
//!
//! The row that says work goes on says so until the work's end is stored, and
//! the work goes on until then too: it writes its end again until the store
//! takes it. So a row never says that work goes on once nothing does it.

use bae_store::database_failure::{DatabaseFailure, FailedDatabaseCall as _};
use bae_store::DbError;
use std::future::Future;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// How long bae waits before it makes a write again that the store refused:
/// nothing tells it that the store works again, such as once a full disk has
/// room.
pub(crate) const WRITE_AGAIN_AFTER: Duration = Duration::from_secs(1);

/// Store the end of `work` with `write`, and return what the write did. A
/// refused write is reported once, as `operation`'s failure, and made again
/// until it lands. `None` when the end stays unstored: `closing` was
/// cancelled, and a library that opens settles the rows the last one left; or
/// what the library stores of the work is damaged, which no wait repairs.
pub(crate) async fn store_end<T, Written>(
    diagnostics: &bae_diagnostics::Diagnostics,
    operation: &'static str,
    work: &(dyn std::fmt::Display + Sync),
    closing: &CancellationToken,
    mut write: impl FnMut() -> Written,
) -> Option<T>
where
    Written: Future<Output = Result<T, DbError>>,
{
    let mut reported = false;
    loop {
        let error = match write().await {
            Ok(written) => return Some(written),
            Err(error) => error,
        };
        let damaged = error.database_failure() == DatabaseFailure::Damaged;
        if !reported || damaged {
            diagnostics.report_failure_as(
                operation,
                &error,
                &format_args!("{work}: {}", bae_util::error_text::CauseChain(&error)),
            );
            reported = true;
        }
        if damaged {
            return None;
        }
        let waited = closing.run_until_cancelled(tokio::time::sleep(WRITE_AGAIN_AFTER)).await;
        if waited.is_none() {
            tracing::debug!("{work}: bae closes before it stored the end: {error}");
            return None;
        }
    }
}

#[cfg(test)]
#[path = "stored_end_tests.rs"]
mod tests;
