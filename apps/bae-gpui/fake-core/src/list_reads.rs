use std::{
    ops::Range,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{
    BridgeListQueries, LibraryListCount, ListViewDelivery, ListViewQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue};

type OpenSections<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;

/// Which row of a window has each of the marks its view was given.
type Marked<Mark> = Vec<(Mark, Option<usize>)>;

/// Owes one open read its answer.
type Owe = Arc<dyn Fn() + Send + Sync>;

/// The open reads that owe their answers again each time what they answer from
/// changes.
#[derive(Clone, Default)]
pub(super) struct Changes(Arc<Mutex<Vec<Owe>>>);

impl Changes {
    /// Run `owe` now and after each change.
    fn follow(&self, owe: impl Fn() + Send + Sync + 'static) {
        owe();
        self.0.lock().unwrap().push(Arc::new(owe));
    }

    pub(super) fn changed(&self) {
        let reads = self.0.lock().unwrap().clone();
        for owe in reads {
            owe();
        }
    }
}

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
    live_list_reads(
        line,
        &Changes::default(),
        list_view,
        key,
        move || rows.clone(),
        |_, _, _: &[()]| Vec::new(),
        move || count.clone(),
        sections,
    )
}

/// The reads of [`list_reads`], whose open window and count answer from `rows` and `count` again
/// each time `changes` changes. The window's answer says what `marked` says of
/// its marks, from the list's rows and the positions the window has.
#[expect(clippy::too_many_arguments, reason = "the parts of one list's reads")]
pub(super) fn live_list_reads<Row, Extra, Sections, Mark>(
    line: &OwedAnswers,
    changes: &Changes,
    list_view: &'static str,
    key: String,
    rows: impl Fn() -> Result<Arc<[Row]>, BridgeError> + Send + Sync + 'static,
    marked: impl Fn(&[Row], Range<usize>, &[Mark]) -> Marked<Mark> + Send + Sync + 'static,
    count: impl Fn() -> Result<LibraryListCount<Extra>, BridgeError> + Send + Sync + 'static,
    sections: Option<OpenSections<Sections>>,
) -> BridgeListQueries<Row, Extra, Sections, Mark>
where
    Row: Clone + Send + Sync + 'static,
    Extra: Send + 'static,
    Sections: Send + 'static,
    Mark: std::fmt::Debug + Send + 'static,
{
    let (rows, marked, count) = (Arc::new(rows), Arc::new(marked), Arc::new(count));
    let (view_changes, count_changes) = (changes.clone(), changes.clone());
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
            let shown = Arc::new(Mutex::new((first, last)));
            let window = Arc::downgrade(&read);
            let rows = rows.clone();
            let answered = shown.clone();
            let marked = marked.clone();
            let marks = Arc::new(Mutex::new(Vec::new()));
            let asked = marks.clone();
            let deliver: Owe = Arc::new(move || {
                let Some(window) = window.upgrade() else { return };
                let (first, last) = *answered.lock().unwrap();
                window.owe(rows().map(|rows| {
                    let start = (first as usize).min(rows.len());
                    let end = (last as usize).saturating_add(1).min(rows.len());
                    let marked = marked(&rows, start..end, &asked.lock().unwrap());
                    ListViewDelivery { start, rows: rows[start..end].to_vec(), marked }
                }));
            });
            let changed = deliver.clone();
            view_changes.follow(move || changed());
            let (line, marks_line) = (view_line.clone(), view_line.clone());
            let marked_again = deliver.clone();
            let superseded = Arc::downgrade(&read);
            Ok(ListViewQuery {
                set_visible: Box::new(move |first, last| {
                    line.record_infallible_with(
                        &format!("{list_view}.set_visible"),
                        &format!("{first}, {last}"),
                    );
                    *shown.lock().unwrap() = (first, last);
                    deliver();
                }),
                set_marks: Box::new(move |asked| {
                    marks_line.record_infallible_with(
                        &format!("{list_view}.set_marked_cards"),
                        &format!("{asked:?}"),
                    );
                    *marks.lock().unwrap() = asked;
                    if let Some(read) = superseded.upgrade() {
                        read.drop_untaken();
                    }
                    marked_again();
                }),
                values: PulledValues::map(read, std::convert::identity),
            })
        }),
        count: Box::new(move || {
            let count = count.clone();
            let answer = move || count();
            Ok(live(&count_line, &count_changes, "subscribe_list_count", &count_key, answer))
        }),
        sections,
    }
}

/// A read that owes `answer` now and after each change.
pub(super) fn live<V: Send + 'static>(
    line: &OwedAnswers,
    changes: &Changes,
    operation: &str,
    arguments: &str,
    answer: impl Fn() -> Result<V, BridgeError> + Send + Sync + 'static,
) -> Arc<PulledValues<V>> {
    let source = PullQueue::with_arguments(line, operation, arguments);
    let read = Arc::downgrade(&source);
    changes.follow(move || {
        if let Some(read) = read.upgrade() {
            read.owe(answer());
        }
    });
    PulledValues::map(source, std::convert::identity)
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
