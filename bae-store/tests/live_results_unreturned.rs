//! The process's count of live-query results no reader has taken. The count
//! is the whole process's, so this test runs in a test binary of its own,
//! where no other test runs a live query.

use bae_store::live_results::{unreturned_results, CovenLiveQuery, LiveQueryEvent, LiveResults};
use std::future::Future;

/// A query whose one run tells the test it started, waits for the test to
/// let it return `1`, and then ends the query.
struct Gated {
    started: Option<tokio::sync::oneshot::Sender<()>>,
    open: std::sync::mpsc::Receiver<()>,
    ran: bool,
}

impl LiveQueryEvent for Gated {
    type Event = u8;
}

impl CovenLiveQuery for Gated {
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        std::future::ready(())
    }

    fn run_changed(&mut self) -> Option<u8> {
        self.started.take().expect("the query runs once").send(()).expect("the test waits");
        self.open.recv().expect("the test lets the run return");
        self.ran = true;
        Some(1)
    }

    fn has_ended(&self) -> bool {
        self.ran
    }
}

/// A gated query's results, a receiver of its start, and the sender that
/// lets its run return.
fn gated() -> (LiveResults<Gated>, tokio::sync::oneshot::Receiver<()>, std::sync::mpsc::Sender<()>)
{
    let (started, run_started) = tokio::sync::oneshot::channel();
    let (opens, open) = std::sync::mpsc::channel();
    let query = Gated { started: Some(started), open, ran: false };
    (LiveResults::new(query, coven::task::HeardBugs::shared()), run_started, opens)
}

/// A run counts from before it runs until a reader takes its result, also
/// while its result waits for a reader that stopped waiting.
#[tokio::test]
async fn a_run_counts_until_a_reader_takes_its_result() {
    assert_eq!(unreturned_results(), 0);

    let (mut results, run_started, opens) = gated();
    tokio::select! {
        _ = results.next() => panic!("the run waits for the test"),
        started = run_started => started.expect("the run starts"),
    }
    assert_eq!(unreturned_results(), 1, "the run counts while it runs");
    opens.send(()).expect("the run waits for the test");
    assert_eq!(unreturned_results(), 1, "the result counts until a reader takes it");
    assert_eq!(results.next().await, Some(1));
    assert_eq!(unreturned_results(), 0, "the result reached its reader");
}
