//! The scripted live queries that this crate's tests read.

use std::future::Future;

/// A live query that answers once.
pub(crate) struct AnswersOnce(pub(crate) Option<u8>);

impl bae_store::live_results::LiveQueryEvent for AnswersOnce {
    type Event = u8;
}

impl bae_store::live_results::CovenLiveQuery for AnswersOnce {
    fn changed(&self) -> impl Future<Output = ()> + Send + 'static {
        std::future::ready(())
    }

    fn run_changed(&mut self) -> Option<u8> {
        self.0.take()
    }

    fn has_ended(&self) -> bool {
        self.0.is_none()
    }

    fn revision(_: &u8) -> u64 {
        0
    }

    fn waits(&self) -> Option<coven::ReaderWaits> {
        None
    }

    fn marked(&self) -> bae_store::live_results::Marked {
        Box::new(|| false)
    }
}
