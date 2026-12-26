//! A [`LiveRead`] holds a live query whose request the caller can change
//! without opening another query, and it resolves each read into the value its
//! screen takes. Nothing runs between calls to [`next`](LiveRead::next): each
//! call reads the query until it gets a value for the request the caller set
//! last.

use super::{CancellableLiveQuery, LiveQueryError, ReadDelivery};
use crate::live_results::{Counted, Delivered};
use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;

/// What a [`LiveRead`] asks its query for. Coven delivers a read that
/// finished after its request was replaced, which keeps a request changing
/// faster than one read from starving the query; whether that read still
/// answers what the reader shows is a fact about the request.
pub trait LiveRequest: Clone + PartialEq + Send + Sync + 'static {
    /// Whether a read for `self` answers the reader once `current` is the
    /// request set.
    fn still_answers(&self, current: &Self) -> bool;
}

/// A read for another id, or none, shows something the reader no longer
/// asks for.
impl<Id: Clone + PartialEq + Send + Sync + 'static> LiveRequest for Option<Id> {
    fn still_answers(&self, current: &Self) -> bool {
        self == current
    }
}

/// A read for another id answers about something the reader no longer asks
/// for.
impl LiveRequest for String {
    fn still_answers(&self, current: &Self) -> bool {
        self == current
    }
}

/// A read for another set of ids answers about ids the reader no longer
/// asks about.
impl<Id: Ord + Clone + Send + Sync + 'static> LiveRequest for BTreeSet<Id> {
    fn still_answers(&self, current: &Self) -> bool {
        self == current
    }
}

/// A read for another window answers about rows the reader no longer asks
/// for.
impl LiveRequest for crate::ListWindow {
    fn still_answers(&self, current: &Self) -> bool {
        self == current
    }
}

/// The read a value came from: the request it answered and that request's
/// revision.
pub struct ReadFor<'a, Request> {
    pub request: &'a Request,
    pub revision: u64,
}

/// A live read whose request changes in place through [`set`](Self::set):
/// one query for as long as the read is open, never one per request. Its
/// query's cancellation is the library's, so closing the library ends it.
/// `E` is the error its query fails with.
pub struct LiveRead<Request, Value, E = crate::DbError> {
    read: Box<dyn Resolved<Request, Value, E>>,
}

impl<Request, Value, E> LiveRead<Request, Value, E>
where
    Request: LiveRequest,
    Value: Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    /// `query`'s reads that answer the request last set, each resolved by
    /// `resolve` from the read it came from and what the query read. A read
    /// `resolve` answers `None` for delivers nothing.
    pub fn new<Projection: Clone + PartialEq + Send + 'static>(
        query: CancellableLiveQuery<Request, Projection, E>,
        resolve: impl FnMut(ReadFor<'_, Request>, Projection) -> Option<Value> + Send + 'static,
    ) -> Self {
        Self {
            read: Box::new(Resolving {
                query,
                current: std::sync::Mutex::new(None),
                resolve: std::sync::Mutex::new(Box::new(resolve)),
            }),
        }
    }
}

impl<Request, Value, E> LiveRead<Request, Value, E> {
    /// Read `request` from now on, and return the revision each read for it
    /// carries. Repeating the standing request keeps its revision and reads
    /// nothing again.
    pub fn set(&self, request: Request) -> Result<u64, LiveQueryError<E>> {
        self.read.set(request)
    }

    /// The wait for the answer to the request set last: it resolves once the
    /// reader that handles the read's values has taken one that answers it, or
    /// a newer request's, and has asked for the next one.
    pub fn request_delivered(&self) -> Delivered {
        self.read.delivery().request_delivered()
    }

    /// The next value that answers the request last set, or the end of the
    /// read. Query errors are values, not the end. For a reader that handles
    /// each value: asking again ends the count of the one the last call
    /// returned.
    pub async fn next(&self) -> Result<Value, LiveQueryError<E>> {
        let value = self.read.next_counted().await;
        self.read.keep(value)
    }

    /// [`Self::next`] for a reader that passes each value on to another: the
    /// value comes with its part of the store's count.
    pub async fn next_counted(&self) -> Counted<Result<Value, LiveQueryError<E>>> {
        self.read.next_counted().await
    }

    /// The read's share of its store's count.
    pub fn delivery(&self) -> &ReadDelivery {
        self.read.delivery()
    }

    /// Stop reading, settle a waiting [`next`](Self::next), and drop the
    /// query once no read holds it, rather than when the reader lets this go.
    pub async fn cancel(&self) {
        self.read.cancel().await;
    }
}

type Pending<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// A live read with the type its query reads hidden, so a read is named by
/// its request and what it delivers alone.
trait Resolved<Request, Value, E>: Send + Sync {
    fn set(&self, request: Request) -> Result<u64, LiveQueryError<E>>;

    fn next_counted(&self) -> Pending<'_, Counted<Result<Value, LiveQueryError<E>>>>;

    fn keep(
        &self,
        value: Counted<Result<Value, LiveQueryError<E>>>,
    ) -> Result<Value, LiveQueryError<E>>;

    fn cancel(&self) -> Pending<'_, ()>;

    fn delivery(&self) -> &ReadDelivery;
}

type Resolve<Request, Projection, Value> =
    Box<dyn FnMut(ReadFor<'_, Request>, Projection) -> Option<Value> + Send>;

struct Resolving<Request, Projection, Value, E> {
    query: CancellableLiveQuery<Request, Projection, E>,
    /// The request last set; a read for another one is delivered only when
    /// it still answers this one. `None` while the query's first request is
    /// the only one. Held while a request is set, so no read is judged
    /// against the request before it.
    current: std::sync::Mutex<Option<Request>>,
    resolve: std::sync::Mutex<Resolve<Request, Projection, Value>>,
}

impl<Request, Projection, Value, E> Resolved<Request, Value, E>
    for Resolving<Request, Projection, Value, E>
where
    Request: LiveRequest,
    Projection: Clone + PartialEq + Send + 'static,
    Value: Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    fn set(&self, request: Request) -> Result<u64, LiveQueryError<E>> {
        let mut current = self.current.lock().expect("live read request mutex poisoned");
        let revision = self.query.set(request.clone())?;
        *current = Some(request);
        Ok(revision)
    }

    fn next_counted(&self) -> Pending<'_, Counted<Result<Value, LiveQueryError<E>>>> {
        Box::pin(async move {
            let answers = |request: &Request| {
                self.current
                    .lock()
                    .expect("live read request mutex poisoned")
                    .as_ref()
                    .is_none_or(|current| request.still_answers(current))
            };
            loop {
                let (event, count) = match self.query.next_counted_answering(answers).await {
                    Ok(event) => event.into_parts(),
                    Err(cancelled) => return Counted::uncounted(Err(cancelled.into())),
                };
                let projection = match event.result {
                    Ok(projection) => projection,
                    Err(error) => return Counted::new(Err(LiveQueryError::Query(error)), count),
                };
                let read = ReadFor { request: &event.request, revision: event.revision.0 };
                let value = {
                    let mut resolve =
                        self.resolve.lock().expect("live read resolve mutex poisoned");
                    resolve(read, projection)
                };
                if let Some(value) = value {
                    return Counted::new(Ok(value), count);
                }
            }
        })
    }

    fn keep(
        &self,
        value: Counted<Result<Value, LiveQueryError<E>>>,
    ) -> Result<Value, LiveQueryError<E>> {
        self.query.handed().hold(value)
    }

    fn cancel(&self) -> Pending<'_, ()> {
        Box::pin(self.query.close())
    }

    fn delivery(&self) -> &ReadDelivery {
        self.query.delivery()
    }
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
