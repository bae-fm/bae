use std::sync::Arc;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{
    BridgeListQueries, LibraryListCount, ListViewDelivery, ListViewQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue};

type OpenSections<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;

/// A list's window over `rows` and its `count`, read under `key`. A window move is recorded under
/// `list_view`.
pub(super) fn list_reads<Row, Extra, Sections>(
    line: &OwedAnswers,
    list_view: &'static str,
    key: String,
    rows: Result<Vec<Row>, BridgeError>,
    count: Result<LibraryListCount<Extra>, BridgeError>,
    sections: Option<OpenSections<Sections>>,
) -> BridgeListQueries<Row, Extra, Sections>
where
    Row: Clone + Send + Sync + 'static,
    Extra: Clone + Send + Sync + 'static,
    Sections: Send + 'static,
{
    let rows = rows.map(Arc::<[Row]>::from);
    let count_line = line.clone();
    let view_line = line.clone();
    let count_key = key.clone();
    BridgeListQueries {
        view: Box::new(move |first, last| {
            let read = PullQueue::with_arguments(
                &view_line,
                "subscribe_list_view",
                &format!("{key}, {first}, {last}"),
            );
            let rows = rows.clone();
            let window = read.clone();
            let line = view_line.clone();
            let deliver = move |first: u64, last: u64| {
                window.owe(rows.as_ref().map_err(Clone::clone).map(|rows| {
                    let start = (first as usize).min(rows.len());
                    let end = (last as usize).saturating_add(1).min(rows.len());
                    ListViewDelivery { start, rows: rows[start..end].to_vec() }
                }));
            };
            deliver(first, last);
            Ok(ListViewQuery {
                set_visible: Box::new(move |first, last| {
                    line.record_infallible_with(
                        &format!("{list_view}.set_visible"),
                        &format!("{first}, {last}"),
                    );
                    deliver(first, last);
                }),
                values: PulledValues::map(read, std::convert::identity),
            })
        }),
        count: Box::new(move || {
            Ok(fixed(&count_line, "subscribe_list_count", &count_key, count.clone()))
        }),
        sections,
    }
}

/// A read that answers `value` once.
pub(super) fn fixed<V: Send + 'static>(
    line: &OwedAnswers,
    operation: &str,
    arguments: &str,
    value: Result<V, BridgeError>,
) -> Arc<PulledValues<V>> {
    let source = PullQueue::with_arguments(line, operation, arguments);
    source.owe(value);
    PulledValues::map(source, std::convert::identity)
}
