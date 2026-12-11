//! A page of a list, pulled as a media browser pulls it.

use bae_store::live_query::LiveValues;
use bae_util::test_channels::HANG_GUARD;

/// `page`'s values, one per pull.
pub(crate) fn page_values<Row: Clone + PartialEq + Send + 'static>(
    page: coven::LiveQuery<Vec<Row>, bae_store::DbError>,
) -> LiveValues<Vec<Row>> {
    LiveValues::new(
        page,
        tokio_util::sync::CancellationToken::new(),
        coven::task::HeardBugs::shared(),
        bae_store::live_query::UnreturnedResults::new(),
    )
}

/// The page's next value.
pub(crate) async fn next_page<Row: Clone + PartialEq + Send + 'static>(
    values: &LiveValues<Vec<Row>>,
) -> Vec<Row> {
    tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("a page answers")
        .expect("the page reads")
}
