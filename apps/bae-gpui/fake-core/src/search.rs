use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{BridgeError, BridgeLibrarySearchSnapshot, BridgeSearchResults};
use bae_gpui_bae_kit_services::LibrarySearch;
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

use crate::{OwedAnswers, PullQueue, RecordedCall};

pub struct FakeSearch {
    line: OwedAnswers,
    reads: Mutex<Vec<Weak<PullQueue<BridgeLibrarySearchSnapshot>>>>,
}

impl FakeSearch {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, reads: Mutex::default() }
    }

    pub fn answer(&self, query: &str, revision: u64, results: BridgeSearchResults) {
        let answer = BridgeLibrarySearchSnapshot {
            query: Some(query.into()),
            request_revision: revision,
            results,
        };
        self.owe_open_reads(Ok(answer));
    }

    /// Fail each open search read with `error`.
    pub fn fail(&self, error: BridgeError) {
        self.owe_open_reads(Err(error));
    }

    /// Give each open search read `answer`, and forget the released ones.
    fn owe_open_reads(&self, answer: Result<BridgeLibrarySearchSnapshot, BridgeError>) {
        self.reads.lock().unwrap().retain(|read| {
            let Some(read) = read.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }

    pub fn library_search(&self) -> LibrarySearch {
        let read: Arc<PullQueue<BridgeLibrarySearchSnapshot>> =
            PullQueue::new(&self.line, "subscribe_library_search");
        let target = Arc::new(Mutex::new((None, 0)));
        let requested = target.clone();
        let fetch = read.clone();
        let cancel = read.clone();
        let values = PulledValues::new(
            move || {
                let read = fetch.clone();
                let requested = requested.clone();
                async move {
                    let answer = read.clone().next().await?;
                    if answer.request_revision != requested.lock().unwrap().1 {
                        read.expect_answer();
                    }
                    Ok(answer)
                }
            },
            move || cancel.clone().cancel(),
        );
        read.owe(Ok(no_query(0)));
        self.reads.lock().unwrap().push(Arc::downgrade(&read));
        let line = self.line.clone();
        LibrarySearch {
            values,
            set_query: Box::new(move |query| {
                line.record(&RecordedCall::new(
                    "subscribe_library_search.set_query",
                    query.as_deref().unwrap_or(""),
                ))?;
                if let Some(error) = line.take_refusal("subscribe_library_search.set_query") {
                    return Err(error);
                }
                let mut target = target.lock().unwrap();
                if target.0 != query {
                    target.0 = query;
                    target.1 += 1;
                    read.expect_answer();
                    if target.0.is_none() {
                        read.owe(Ok(no_query(target.1)));
                    }
                }
                Ok(target.1)
            }),
        }
    }
}

fn no_query(request_revision: u64) -> BridgeLibrarySearchSnapshot {
    BridgeLibrarySearchSnapshot {
        query: None,
        request_revision,
        results: BridgeSearchResults::default(),
    }
}
