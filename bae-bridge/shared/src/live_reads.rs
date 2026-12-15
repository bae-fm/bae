//! The live reads an area builds its screens' subscriptions over: each read
//! follows one live query of the library's and moves to another id or request
//! in place.

mod detail_snapshot;

pub use detail_snapshot::{DetailSnapshot, LiveDetail};

use bae_app_base::LibraryManager;
use bae_store::live_query::LiveRead;

/// A live read that follows the request set on it: `query` starts with no
/// request, a new request points it at that, and each value it reads becomes
/// a snapshot of the request it was read for.
pub fn follow_request<Request, Projection, Snapshot>(
    library: &LibraryManager,
    query: coven::ReconfigurableLiveQuery<Option<Request>, Projection, bae_store::DbError>,
    snapshot: impl Fn(&Option<Request>, Projection) -> Snapshot + Send + 'static,
) -> LiveRead<Option<Request>, Snapshot>
where
    Projection: Clone + PartialEq + Send + 'static,
    Snapshot: Send + 'static,
    Request: Clone + PartialEq + Send + Sync + 'static,
{
    LiveRead::new(library.until_closed(query), move |read, projection| {
        Some(snapshot(read.request, projection))
    })
}

/// A detail read through `query`, which starts with no id: each value
/// resolved for the id it was read for. A new id points the same query at it.
pub fn detail_read<Projection, Value, Id>(
    library: &LibraryManager,
    query: coven::ReconfigurableLiveQuery<Option<Id>, Projection, bae_store::DbError>,
    resolve: impl Fn(Projection) -> Option<Value> + Send + 'static,
) -> LiveDetail<Value, Id>
where
    Projection: Clone + PartialEq + Send + 'static,
    Value: Send + 'static,
    Id: Clone + PartialEq + Send + Sync + 'static,
{
    follow_request(library, query, move |id, projection| DetailSnapshot {
        id: id.clone(),
        value: resolve(projection),
    })
}
