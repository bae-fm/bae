//! The main window's albums while a read of their new order fails.

use std::num::NonZeroU32;

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeError, BridgeErrorCategory, BridgeSortCriterion,
    BridgeSortDirection::Descending, BridgeSortField::DateAdded,
};
use bae_gpui_fake_core::FakeAlbumListing;
use bae_gpui_work_budgets::library_press;
use gpui::{point, px, Bounds, Pixels, TestAppContext};

use super::app_stage::{
    answer_album_page, at, card, cards, click, open, paints, right_click, settle, ALBUMS,
    PAGE_WINDOW_SIZE,
};
use crate::{album_page::stage::page, grid_fixture::Albums};

/// The album in the middle of the list.
const MIDDLE: usize = ALBUMS / 2;

fn bounds_of(app: &mut FakeApp, number: usize) -> Bounds<Pixels> {
    card(app, number).unwrap_or_else(|| panic!("no card of album {number}"))
}

fn detail(app: &mut FakeApp) -> Bounds<Pixels> {
    app.window.visual.debug_bounds("album-detail").expect("the album's page shows")
}

/// With the middle album's page open, has `fail` make a read of the list fail with the error
/// it is given, and asks for the other direction, with `answer_first` run before the app takes
/// the other answers. The grid keeps drawing the old order, the window's alert shows why, and
/// Add to queue on a card goes in the old order. Then the read answers, and the grid draws the
/// new order with the album's page where it was.
async fn resorts_while_a_read_fails(
    fail: impl FnOnce(&FakeAlbumListing, BridgeError),
    answer_first: impl FnOnce(&mut FakeApp),
) {
    let mut listing = None;
    let mut app = open(|library| {
        library.tracks_of_choices = Some(Ok(vec!["track".into()]));
        library.queue_add = Some(Ok(NonZeroU32::new(1)));
        listing = Some(library.browse.listing.clone());
    })
    .await;
    let listing = listing.expect("the app opens the library");
    app.cx.update(|cx| cx.set_reduce_motion(true));
    app.window.resize(PAGE_WINDOW_SIZE);
    settle(&mut app);
    // Down the list until the middle album's card is near the top of the window.
    while card(&mut app, MIDDLE).is_none_or(|bounds| bounds.top() > px(500.)) {
        app.window.wheel(point(px(300.), px(700.)), point(0., -5.));
        settle(&mut app);
    }
    let middle = bounds_of(&mut app, MIDDLE).center();
    click(&mut app.window, middle);
    let request = BridgeAlbumDetailRequest {
        album_id: format!("album-{MIDDLE}"),
        chosen_release_id: None,
        track_id: None,
    };
    let release = format!("release-of-album-{MIDDLE}");
    answer_album_page(&mut app, &request, &page(MIDDLE, &[&release], &release));
    let open_detail = detail(&mut app);
    let drawn = cards(&mut app);

    let failure = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    fail(&listing, failure);
    let sort = at(&mut app, "Descending");
    app.counted(library_press("Sort the albums while a read of the new order fails", 3), |app| {
        click(&mut app.window, sort);
        answer_first(app);
    });

    assert_eq!(app.shown_error_detail().as_deref(), Some("locked"));
    assert!(!paints(&mut app, "Could not read your library"));
    assert_eq!(detail(&mut app), open_detail);
    assert_eq!(cards(&mut app), drawn);
    let ok = at(&mut app, "OK");
    app.interaction(library_press("Close the alert of the failed read", 1), |window| {
        click(window, ok)
    });
    assert_eq!(app.shown_error_detail(), None);

    let middle = bounds_of(&mut app, MIDDLE).center();
    app.interaction(library_press("Open a card's menu", 1), |window| right_click(window, middle));
    let add = at(&mut app, "Add to queue");
    app.interaction(library_press("Add a card's album to the queue", 2), |window| {
        click(window, add)
    });
    let old_sort = vec![BridgeSortCriterion { field: DateAdded, direction: Descending }];
    let asked = app.host.line.arguments("track_ids_of_choices");
    let in_old_order = format!(", {old_sort:?}, false");
    assert!(asked.len() == 1 && asked[0].ends_with(&in_old_order), "{asked:?}");

    // The albums' next change answers the read again.
    let (rows, sections) = Albums::flat(ALBUMS).listed();
    listing.change(rows, sections);
    settle(&mut app);

    assert_eq!(detail(&mut app), open_detail);
    let (older, newer) = (bounds_of(&mut app, MIDDLE + 1), bounds_of(&mut app, MIDDLE - 1));
    assert!(
        (older.top(), older.left()) < (newer.top(), newer.left()),
        "the oldest album comes first: {older:?} {newer:?}"
    );
    app.finish();
}

#[gpui::test]
async fn a_failed_sort_keeps_the_open_album_and_the_old_order(_cx: &mut TestAppContext) {
    resorts_while_a_read_fails(|listing, failure| listing.fail_rows(Some(failure)), |_| {}).await;
}

#[gpui::test]
async fn sorting_keeps_the_old_order_while_the_count_read_fails(_cx: &mut TestAppContext) {
    resorts_while_a_read_fails(
        |listing, failure| listing.fail_counts(Some(failure)),
        |app| {
            app.window.visual.run_until_parked();
            // The rows answer before the count, so the count fails for a list that has rows.
            assert!(app.host.line.hand_on("subscribe_list_view"));
        },
    )
    .await;
}
