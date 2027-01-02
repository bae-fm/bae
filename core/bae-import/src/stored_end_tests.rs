use super::*;
use bae_diagnostics::{Diagnostics, RecordingBugReporter};
use std::cell::Cell;
use std::sync::Arc;

fn refused() -> DbError {
    std::io::Error::other("the disk is full").into()
}

/// Each refused write is made again after the wait, and the refusal is reported
/// once.
#[tokio::test(start_paused = true)]
async fn a_refused_end_is_written_until_it_lands_and_reported_once() {
    let bugs = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let writes = Cell::new(0);

    let stored = store_end(&diagnostics, "End it", &"the work", &CancellationToken::new(), || {
        writes.set(writes.get() + 1);
        let refusing = writes.get() < 4;
        async move {
            if refusing {
                Err(refused())
            } else {
                Ok("stored")
            }
        }
    })
    .await;

    assert_eq!(stored, Some("stored"));
    assert_eq!(writes.get(), 4);
    assert_eq!(bugs.reports().len(), 1, "{:?}", bugs.reports());
}

/// A library that closes waits for no store to work again: the end is tried
/// once.
#[tokio::test(start_paused = true)]
async fn a_closing_library_tries_the_end_once() {
    let closing = CancellationToken::new();
    closing.cancel();
    let writes = Cell::new(0);

    let stored = store_end(&Diagnostics::noop(), "End it", &"the work", &closing, || {
        writes.set(writes.get() + 1);
        async { Err::<(), _>(refused()) }
    })
    .await;

    assert_eq!(stored, None);
    assert_eq!(writes.get(), 1);
}
