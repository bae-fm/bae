//! The rows a list's window has on the fake.

use std::{ops::Range, sync::Arc, task::Poll};

use bae_gpui_bae_kit_services::{BridgeListQueries, LibraryListCount, ListViewDelivery};
use bae_gpui_bae_kit_store::{PulledSubscription as _, PulledValues};

use super::{live_list_reads, Beside, Changes};
use crate::fake_core_contract::poll;
use crate::OwedAnswers;

/// The positions of the rows in the window's next answer, or `None` when it owes none.
fn next_rows(
    line: &OwedAnswers,
    values: &Arc<PulledValues<ListViewDelivery<usize>>>,
) -> Option<Range<usize>> {
    let mut next = Box::pin(values.clone().next());
    assert!(poll(&mut next).is_pending());
    if !line.hand_on_next() {
        return None;
    }
    let Poll::Ready(answer) = poll(&mut next) else { panic!("the window handed on no answer") };
    let answer = answer.expect("the window reads its rows");
    Some(answer.start..answer.start + answer.rows.len())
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
        |_, _, _: &[()]| Beside::default(),
        || Ok(LibraryListCount { rows: 100, items: 100, extra: () }),
        None,
        None,
    );
    let view = (queries.view)(20, 29).expect("the fake opens a window");
    assert_eq!(next_rows(&line, &view.values), Some(10..40));

    // More than half a screen from each edge, the window stays.
    (view.set_visible)(24, 33);
    assert_eq!(next_rows(&line, &view.values), None);

    // Within half a screen of its end, it starts again a screen above the rows on screen.
    (view.set_visible)(26, 35);
    assert_eq!(next_rows(&line, &view.values), Some(16..46));

    // A jump past the window reads around where it lands.
    (view.set_visible)(90, 99);
    assert_eq!(next_rows(&line, &view.values), Some(80..100));
}
