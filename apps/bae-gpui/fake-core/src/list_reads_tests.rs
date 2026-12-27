//! The rows a list's window has on the fake.

use std::{
    ops::Range,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    task::Poll,
};

use bae_gpui_bae_kit::{BridgeError, BridgeRowsOnScreen};
use bae_gpui_bae_kit_services::{
    BesideRows, BridgeListQueries, LibraryListCount, ListViewDelivery,
};
use bae_gpui_bae_kit_store::{PulledSubscription as _, PulledValues};

use super::{live_list_reads, Changes};
use crate::fake_core_contract::poll;
use crate::OwedAnswers;

/// The rows from `first` to `last` of a screen that keeps no top row.
fn on_screen(first: u64, last: u64) -> BridgeRowsOnScreen {
    BridgeRowsOnScreen { first, last, keeps_top_row: false }
}

/// The positions of the rows in the window's next answer.
type Rows = Result<Range<usize>, BridgeError>;

/// The window's next answer, or `None` when it owes none.
fn next_rows(
    line: &OwedAnswers,
    values: &Arc<PulledValues<ListViewDelivery<usize>>>,
) -> Option<Rows> {
    let mut next = Box::pin(values.clone().next());
    assert!(poll(&mut next).is_pending());
    if !line.hand_on_next() {
        return None;
    }
    let Poll::Ready(answer) = poll(&mut next) else { panic!("the window handed on no answer") };
    Some(answer.map(|answer| answer.start..answer.start + answer.rows.len()))
}

#[test]
fn a_window_has_a_screen_of_rows_on_each_side_and_moves_near_its_edge() {
    let line = OwedAnswers::default();
    let queries: BridgeListQueries<usize, (), ()> = live_list_reads(
        &line,
        &Changes::default(),
        "rows",
        "rows".into(),
        || Ok((0..100).collect()),
        |_, _, _: &[()]| BesideRows::Nothing,
        || Ok(LibraryListCount { rows: 100, items: 100, extra: () }),
        None,
        None,
        None,
    );
    let view = (queries.view)(on_screen(20, 29)).expect("the fake opens a window");
    assert_eq!(next_rows(&line, &view.values), Some(Ok(10..40)));

    // More than half a screen from each edge, the window stays.
    (view.set_visible)(on_screen(24, 33));
    assert_eq!(next_rows(&line, &view.values), None);

    // Within half a screen of its end, it starts again a screen above the rows on screen.
    (view.set_visible)(on_screen(26, 35));
    assert_eq!(next_rows(&line, &view.values), Some(Ok(16..46)));

    // A jump past the window reads around where it lands.
    (view.set_visible)(on_screen(90, 99));
    assert_eq!(next_rows(&line, &view.values), Some(Ok(80..100)));
}

#[test]
fn a_window_whose_rerun_fails_still_moves_near_its_edge() {
    let line = OwedAnswers::default();
    let changes = Changes::default();
    let failing = Arc::new(AtomicBool::new(false));
    let fails = failing.clone();
    let error = BridgeError::internal("The list failed".to_string());
    let failure = error.clone();
    let queries: BridgeListQueries<usize, (), ()> = live_list_reads(
        &line,
        &changes,
        "rows",
        "rows".into(),
        move || {
            if fails.load(Ordering::SeqCst) {
                return Err(failure.clone());
            }
            Ok((0..100).collect())
        },
        |_, _, _: &[()]| BesideRows::Nothing,
        || Ok(LibraryListCount { rows: 100, items: 100, extra: () }),
        None,
        None,
        None,
    );
    let view = (queries.view)(on_screen(20, 29)).expect("the fake opens a window");
    assert_eq!(next_rows(&line, &view.values), Some(Ok(10..40)));

    failing.store(true, Ordering::SeqCst);
    changes.changed();
    assert_eq!(next_rows(&line, &view.values), Some(Err(error)));

    // Core's view keeps the answer it had, so a report near its edge reads again.
    failing.store(false, Ordering::SeqCst);
    (view.set_visible)(on_screen(26, 35));
    assert_eq!(next_rows(&line, &view.values), Some(Ok(16..46)));
}
