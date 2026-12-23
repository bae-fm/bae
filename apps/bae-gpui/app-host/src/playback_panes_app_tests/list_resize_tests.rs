//! A list takes a window that a drag makes shorter with one draw for each size.

use std::collections::BTreeSet;

use bae_gpui_bae_kit::BridgeArtistSummary;
use bae_gpui_work_budgets::resize_person_list;
use gpui::{px, size, TestAppContext};

use crate::library_browse_app_tests::people_window::{
    artists, Listed, PeopleWindow, HEIGHT, WIDTH,
};

#[gpui::test]
async fn browse_list_body(cx: &mut TestAppContext) {
    const STEPS: usize = 30;
    let listed = Listed { artists: artists(200), ..Default::default() };
    let mut window = PeopleWindow::open(listed, cx).await;
    window.show::<BridgeArtistSummary>();
    let reported = window.reports().len();
    window.counter.take();

    for step in 1..=STEPS {
        window.input.resize(size(px(WIDTH), px(HEIGHT - 5. * step as f32)));
        window.settle();
    }

    // The list asks for its rows again only when the rows in view change, and each of those
    // answers draws once.
    let changes = window.reports().split_off(reported);
    let spans: BTreeSet<_> = changes.iter().copied().collect();
    assert_eq!(changes.len(), spans.len(), "a span was asked for twice: {changes:?}");
    resize_person_list(STEPS + changes.len())
        .check(&window.counter.take())
        .unwrap_or_else(|error| panic!("{error}"));
}
