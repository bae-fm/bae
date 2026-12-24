//! How a test checks what moved a live query.

use crate::ListWindow;
use bae_util::test_channels::HANG_GUARD;

/// Move `live` to `request` and return the event answering it, asserting the
/// move alone caused that run. Every commit since the query's last value is
/// read into the same run, so one touching anything the query reads makes the
/// cause `RequestAndDatabaseChanged`.
pub async fn next_run_is_only_the_request<Request, Value, E>(
    live: &mut coven::ReconfigurableLiveQuery<Request, Value, E>,
    request: Request,
) -> coven::ReconfigurableLiveQueryEvent<Request, Value, E>
where
    Request: Clone + PartialEq + Send + Sync + 'static,
    Value: Clone + PartialEq + Send + 'static,
    E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
{
    let revision = live.requests().set(request).expect("the subscription is open");
    let event = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a new request reruns the query")
        .expect("the query stays open");
    assert_eq!(event.revision, revision);
    assert_eq!(
        event.cause,
        coven::LiveQueryCause::Request,
        "a commit since the last value touched what the query reads"
    );
    event
}

/// The window of a list from its top, up to 50 rows.
pub fn top_window() -> ListWindow {
    ListWindow::top(50)
}

/// `page`'s values, one per pull, as a media browser pulls a page.
pub fn page_values<Row: Clone + PartialEq + Send + 'static>(
    page: coven::LiveQuery<Vec<Row>, crate::DbError>,
) -> crate::live_query::LiveValues<Vec<Row>> {
    crate::live_query::LiveValues::new(
        page,
        tokio_util::sync::CancellationToken::new(),
        coven::task::HeardBugs::shared(),
        crate::live_query::UndeliveredChanges::new(coven::task::HeardBugs::shared()),
    )
}

/// The page's next value.
pub async fn next_page<Row: Clone + PartialEq + Send + 'static>(
    values: &crate::live_query::LiveValues<Vec<Row>>,
) -> Vec<Row> {
    tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("a page answers")
        .expect("the page reads")
}
