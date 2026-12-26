//! This module holds a coven live query that a caller can change and cancel;
//! [`LiveRead`], which turns the query's rows into the values a screen draws;
//! and [`LiveValues`], which a surface only reads values from.
//!
//! A subscription hands a UI a stream of values and takes back requests for
//! different ones. Three things make that work: the query, the handle that
//! replaces its request, and a cancellation that refuses every later request
//! and settles the read a caller is already waiting on. Every subscription a
//! surface pulls values from — the browse lists, the searches, the import
//! list — owns exactly this, and owns it through here.
//!
//! The cancellation is the library's too: one is made only by the library
//! manager's `until_closed`, and closing the library cancels it before the
//! store closes, so no subscription answers with the closed store.
//!
//! A query whose run panics answers once with the bug, then ends. Whoever
//! awaits a coven query reports such a bug, and every subscription a surface
//! pulls is awaited here, so each takes the bug sink it reports to.

use crate::live_results::{Counted, Handed, LiveResults, Undelivered};
use tokio_util::sync::CancellationToken;

mod read;
mod values;
/// A store's changes on their way to its screens, and one live read's share
/// of them.
pub use crate::live_results::{ReadDelivery, ScreenPull, UndeliveredChanges};
/// Where a live source reports a panic around a coven run.
pub use coven::task::BugSinkRef;
pub use read::{LiveRead, LiveRequest};
pub use values::{IntoLiveSource, LiveSource, LiveValues, NextValue};

/// The subscription is over: it was cancelled, or its query is gone or has
/// ended.
#[derive(Debug)]
pub struct LiveQueryCancelled;

/// Why a subscription's read or request got no answer. `E` is the error its
/// query fails with: the store's, or that of the domain whose read it is.
#[derive(Debug, thiserror::Error)]
pub enum LiveQueryError<E = crate::DbError> {
    /// The surface cancelled, or the library closed.
    #[error("live query cancelled")]
    Cancelled,
    /// The query's read failed. The next write that reruns it delivers
    /// again, unless the failure holds a bug: a run that panicked, reported
    /// as it arrived, or an earlier bug the store failed with. The query has
    /// ended then.
    #[error(transparent)]
    Query(E),
}

impl<E: bae_util::task_failure::ReportedBug> bae_util::task_failure::ReportedBug
    for LiveQueryError<E>
{
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Cancelled => None,
            Self::Query(error) => error.reported_bug(),
        }
    }
}

/// The live query ending is the subscription's cancellation.
impl<E> From<LiveQueryCancelled> for LiveQueryError<E> {
    fn from(_: LiveQueryCancelled) -> Self {
        Self::Cancelled
    }
}

/// The revision of the request last set and, until the reader takes an
/// event that answers it, that request's part of the store's count: coven
/// counts the queries a write changed, and not those a new request reruns.
#[derive(Default)]
struct Asked {
    revision: u64,
    count: Option<Undelivered>,
}

/// A reconfigurable live query and the cancellation that ends it. `E` is the
/// error its query fails with.
pub struct CancellableLiveQuery<Request, Projection, E = crate::DbError> {
    requests: std::sync::Mutex<Option<coven::LiveQueryRequests<Request>>>,
    query: tokio::sync::Mutex<
        Option<LiveResults<coven::ReconfigurableLiveQuery<Request, Projection, E>>>,
    >,
    cancellation: CancellationToken,
    /// The part of the store's count of the event [`Self::next`] last
    /// returned, until the reader asks again or cancels.
    handed: std::sync::Mutex<Handed>,
    /// The request last set, while no run has answered it.
    asked: std::sync::Mutex<Asked>,
    /// The query's share of the count of the store it reads.
    delivery: ReadDelivery,
    /// Where a bug a run of the query carries goes as it arrives.
    bugs: coven::task::BugSinkRef,
    /// How often the query had run when it last returned an event, kept
    /// here because a waiting read holds the query itself.
    #[cfg(any(test, feature = "test-utils"))]
    runs: std::sync::Mutex<coven::LiveQueryRuns>,
}

impl<Request, Projection, E> CancellableLiveQuery<Request, Projection, E>
where
    Request: Clone + PartialEq + Send + Sync + 'static,
    Projection: Clone + PartialEq + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    /// `query`, ended by `cancel` or by `cancellation`, reporting a bug a
    /// run carries to `bugs`, its first value and each run's result counted in
    /// `undelivered`, the count of the store the query reads, until the reader
    /// that handles it asks again.
    pub fn new(
        query: coven::ReconfigurableLiveQuery<Request, Projection, E>,
        cancellation: CancellationToken,
        bugs: coven::task::BugSinkRef,
        undelivered: UndeliveredChanges,
    ) -> Self {
        let requests = query.requests();
        #[cfg(any(test, feature = "test-utils"))]
        let runs = query.runs();
        let results = LiveResults::new(query, bugs.clone(), undelivered);
        Self {
            requests: std::sync::Mutex::new(Some(requests)),
            #[cfg(any(test, feature = "test-utils"))]
            runs: std::sync::Mutex::new(runs),
            delivery: results.delivery().clone(),
            query: tokio::sync::Mutex::new(Some(results)),
            asked: std::sync::Mutex::new(Asked::default()),
            cancellation,
            handed: std::sync::Mutex::new(Handed::default()),
            bugs,
        }
    }

    /// The query's share of its store's count.
    pub fn delivery(&self) -> &ReadDelivery {
        &self.delivery
    }

    /// How often the query had run when it last returned an event, for a
    /// test that asks how often a write reran it: a run whose result was
    /// unchanged counts once a later event returns.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn runs(&self) -> coven::LiveQueryRuns {
        *self.runs.lock().expect("live query run count mutex poisoned")
    }

    /// Evaluate a new absolute request and return the revision that will
    /// deliver it. Repeating the standing request keeps its revision. A new
    /// request counts as a change on its way from now until the reader takes
    /// an event that answers it.
    #[expect(
        clippy::map_err_ignore,
        reason = "coven refuses a request only because its query is gone, which is this cancellation"
    )]
    pub fn set(&self, request: Request) -> Result<u64, LiveQueryCancelled> {
        if self.cancellation.is_cancelled() {
            return Err(LiveQueryCancelled);
        }
        // Held over the request, so that no event answers it before it is
        // counted.
        let mut asked = self.asked();
        let count = self.delivery.part();
        let revision = self.delivery.set_request(|| {
            self.requests
                .lock()
                .expect("live query request mutex poisoned")
                .as_ref()
                .ok_or(LiveQueryCancelled)?
                .set(request)
                .map(|revision| revision.0)
                .map_err(|_| LiveQueryCancelled)
        })?;
        if revision != asked.revision {
            *asked = Asked { revision, count: Some(count) };
        }
        Ok(revision)
    }

    /// The next value, its revision, and why it was produced — or the end of
    /// the subscription. Query errors are events, not the end; one that
    /// carries a bug is reported as it arrives. For a reader that handles
    /// each event: asking again ends the count of the one the last call
    /// returned.
    pub async fn next(
        &self,
    ) -> Result<coven::ReconfigurableLiveQueryEvent<Request, Projection, E>, LiveQueryCancelled>
    {
        self.next_answering(|_| true).await
    }

    /// [`Self::next`] for a reader that shows only the events whose request
    /// `answers` it, as [`Self::next_counted_answering`] gives them.
    pub async fn next_answering(
        &self,
        answers: impl Fn(&Request) -> bool,
    ) -> Result<coven::ReconfigurableLiveQueryEvent<Request, Projection, E>, LiveQueryCancelled>
    {
        let event = self.next_counted_answering(answers).await?;
        Ok(self.handed().hold(event))
    }

    /// The next event whose request `answers` the reader. An event for a
    /// request it replaced is dropped, and the saves that waited for it wait
    /// for the next run.
    pub async fn next_counted_answering(
        &self,
        answers: impl Fn(&Request) -> bool,
    ) -> Result<
        Counted<coven::ReconfigurableLiveQueryEvent<Request, Projection, E>>,
        LiveQueryCancelled,
    > {
        loop {
            let event = self.next_counted().await?;
            if answers(&event.value.request) {
                return Ok(event);
            }
            let (_replaced, count) = event.into_parts();
            self.delivery.refused(count);
        }
    }

    /// [`Self::next`] for a reader that passes each event on to another: the
    /// event comes with its part of the store's count.
    pub async fn next_counted(
        &self,
    ) -> Result<
        Counted<coven::ReconfigurableLiveQueryEvent<Request, Projection, E>>,
        LiveQueryCancelled,
    > {
        self.handed().asks_again();
        tokio::select! {
            biased;
            () = self.cancellation.cancelled() => Err(LiveQueryCancelled),
            event = async {
                let mut query = self.query.lock().await;
                let query = query.as_mut().ok_or(LiveQueryCancelled)?;
                let event = query.next_counted().await.ok_or(LiveQueryCancelled);
                {
                    // The event's own part of the count takes over from
                    // that of the request it answers. An ended query answers
                    // no request.
                    let mut asked = self.asked();
                    if event
                        .as_ref()
                        .map_or(true, |event| event.value.revision.0 >= asked.revision)
                    {
                        asked.count = None;
                    }
                }
                if let Ok(counted) = &event {
                    if let Err(error) = &counted.value.result {
                        coven::task::report_carried(self.bugs.as_ref(), error);
                    }
                }
                #[cfg(any(test, feature = "test-utils"))]
                {
                    *self.runs.lock().expect("live query run count mutex poisoned") =
                        query.with(|query| query.runs());
                }
                event
            } => event,
        }
    }
}

impl<Request, Projection, E> CancellableLiveQuery<Request, Projection, E> {
    fn asked(&self) -> std::sync::MutexGuard<'_, Asked> {
        self.asked.lock().expect("live query asked mutex poisoned")
    }

    /// The part of the store's count of what the reader last took.
    pub(crate) fn handed(&self) -> std::sync::MutexGuard<'_, Handed> {
        self.handed.lock().expect("live query count mutex poisoned")
    }

    /// Refuse every later request and settle a waiting read. The query itself
    /// lives until [`Self::close`] takes it, or until this is dropped.
    pub(crate) fn cancel(&self) {
        self.cancellation.cancel();
        self.delivery.end();
        self.handed().end();
        self.asked().count = None;
        self.requests.lock().expect("live query request mutex poisoned").take();
    }

    /// Cancel, then drop the query once no read holds it.
    pub async fn close(&self) {
        self.cancel();
        self.query.lock().await.take();
    }
}

impl<Request, Projection, E> Drop for CancellableLiveQuery<Request, Projection, E> {
    fn drop(&mut self) {
        self.cancel();
    }
}
