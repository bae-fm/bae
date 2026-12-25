//! A switch between the Library's views: each keeps its scroll, and the heading matches it.

use bae_gpui_bae_kit::BridgeAlbumsList;
use bae_gpui_services::ui_store::LibraryBrowserMode::{Albums, Artists, Composers};
use bae_gpui_work_budgets::{library_press, scroll_person_list, scroll_under_collapsed_heading};
use gpui::{px, Pixels, TestAppContext};

use super::stage::{artists_by_name, composers_by_name, Fixture, LibraryStage};

/// Scroll the artists or composers list down until the heading has collapsed.
fn scroll_down(stage: &mut LibraryStage) {
    stage.wheel(-20.);
}

/// Expect the window to have asked, after `before`, for one count and one view, each of `list`.
fn expect_opened(stage: &LibraryStage, before: [Vec<String>; 2], list: &BridgeAlbumsList) {
    let list = format!("{list:?}");
    let expected = before.map(|mut reads| {
        reads.push(list.clone());
        reads
    });
    assert_eq!(stage.list_reads(), expected);
}

/// Expect `row` within a point of `top`, how far down the window it was.
fn expect_row_at(stage: &mut LibraryStage, row: &str, top: Pixels) {
    let now = stage.named(row).y;
    assert!((now - top).abs() < px(1.), "{row} is at {now}, not at {top}");
}

#[gpui::test]
async fn lists_keep_their_scroll(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 80, ..Fixture::default() }, cx).await;
    let expanded = stage.heading();
    let reads = stage.list_reads();
    stage.show_mode(Artists);
    expect_opened(&stage, reads, &artists_by_name());
    let reads = stage.list_reads();
    let top = stage.painted("Artist 0");
    scroll_down(&mut stage);
    let collapsed = stage.heading();
    let left = stage.painted("Artist 0");
    let left_at = stage.named(&left[0]).y;
    assert!(collapsed < expanded, "{collapsed} is not above {expanded}");
    assert_ne!(left.first(), top.first());

    stage.within(library_press("Show the albums after a scroll of the artists", 1), |stage| {
        stage.show_mode(Albums);
    });
    assert_eq!(stage.heading(), expanded, "over the albums at their top");
    scroll_down(&mut stage);
    assert_eq!(stage.heading(), collapsed, "over the scrolled albums");
    let cards = stage.painted("Album ");

    stage.within(library_press("Return to the artists from the albums", 2), |stage| {
        stage.show_mode(Artists);
    });
    assert_eq!(stage.painted("Artist 0"), left);
    expect_row_at(&mut stage, &left[0], left_at);
    assert_eq!(stage.heading(), collapsed);
    assert_eq!(stage.list_reads(), reads, "a return to a list opens no read");

    stage.within(library_press("Show the composers after a scroll", 3), |stage| {
        stage.show_mode(Composers);
    });
    expect_opened(&stage, reads, &composers_by_name());
    let reads = stage.list_reads();
    assert_eq!(stage.painted("Composer 0").first().map(String::as_str), Some("Composer 000"));
    assert_eq!(stage.heading(), expanded);

    stage.within(library_press("Return to the artists from the composers", 2), |stage| {
        stage.show_mode(Artists);
    });
    assert_eq!(stage.painted("Artist 0"), left);
    expect_row_at(&mut stage, &left[0], left_at);
    assert_eq!(stage.heading(), collapsed);
    assert_eq!(stage.list_reads(), reads, "a return to a list opens no read");

    stage.show_mode(Albums);
    assert_eq!(stage.painted("Album "), cards, "the grid kept its scroll");
    assert_eq!(stage.heading(), collapsed);
    stage.close();
}

/// Scroll the artists, then show a view that has no list, and expect the heading expanded.
async fn expanded_after_the_artists(
    fixture: Fixture,
    fails: bool,
    words: &str,
    cx: &mut TestAppContext,
) {
    let mut stage = LibraryStage::open(fixture, cx).await;
    let expanded = stage.heading();
    stage.show_mode(Artists);
    scroll_down(&mut stage);
    assert!(stage.heading() < expanded);
    if fails {
        stage.fail_lists(true);
    }

    stage.within(library_press("Show a view with no list", 2), |stage| {
        stage.show_mode(Composers);
    });

    assert_eq!(stage.heading(), expanded);
    assert!(stage.paints(words), "{:?}", stage.words());
    stage.close();
}

mod heading_expands_over_a_view_with_no_list {
    use super::*;

    #[gpui::test]
    async fn empty(cx: &mut TestAppContext) {
        let fixture = Fixture { composers: Vec::new(), ..Fixture::default() };
        expanded_after_the_artists(fixture, false, "No composer credits in your library", cx).await;
    }

    #[gpui::test]
    async fn unreadable(cx: &mut TestAppContext) {
        expanded_after_the_artists(Fixture::default(), true, "Could not read your library", cx)
            .await;
    }
}

/// Show the albums, which have no grid, after a scroll of the artists.
fn expanded_over_albums(mut stage: LibraryStage, expanded: gpui::Pixels, words: &str) {
    stage.show_mode(Artists);
    scroll_down(&mut stage);
    assert!(stage.heading() < expanded);

    stage.within(library_press("Show albums with no grid", 1), |stage| {
        stage.show_mode(Albums);
    });

    assert_eq!(stage.heading(), expanded);
    assert!(stage.paints(words), "{:?}", stage.words());
    stage.close();
}

mod heading_expands_over_albums_with_no_grid {
    use super::*;

    #[gpui::test]
    async fn empty(cx: &mut TestAppContext) {
        let fixture = Fixture { albums: 0, ..Fixture::default() };
        let mut stage = LibraryStage::open(fixture, cx).await;
        let expanded = stage.heading();
        expanded_over_albums(stage, expanded, "No albums");
    }

    #[gpui::test]
    async fn unreadable(cx: &mut TestAppContext) {
        let fixture = Fixture { lists_fail: true, ..Fixture::default() };
        let mut stage = LibraryStage::open(fixture, cx).await;
        let expanded = stage.heading();
        stage.fail_lists(false);
        expanded_over_albums(stage, expanded, "Could not read your library");
    }
}

#[gpui::test]
async fn a_failed_read_of_the_albums_is_retried_in_its_place(cx: &mut TestAppContext) {
    let fixture = Fixture { lists_fail: true, ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    assert!(stage.paints("Could not read your library"), "{:?}", stage.words());
    stage.fail_lists(false);

    stage.within(library_press("Retry the read of the albums", 7), |stage| {
        stage.click_named("Retry");
    });

    assert!(stage.shows("album-card-album-40-"), "{:?}", stage.words());
    stage.close();
}

/// Each step of a scroll through the collapse draws once: the heading reads how far it has
/// collapsed as it lays out, and nothing draws again for it.
#[gpui::test]
async fn scroll_gives_the_heading_no_input(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    let expanded = stage.heading();
    stage.show_mode(Artists);

    for _ in 0..5 {
        stage.within(scroll_person_list(), |stage| stage.wheel(-1.));
    }

    let stepped = stage.heading();
    assert!(stepped < expanded);
    scroll_down(&mut stage);
    assert_eq!(stage.heading(), stepped, "the steps collapsed the heading fully");
    stage.close();
}

/// The albums take the heading through its collapse, and once they have, it stays where it is
/// while they scroll on.
#[gpui::test]
async fn a_collapsed_heading_stays_where_it_is(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 80, ..Fixture::default() }, cx).await;
    let expanded = stage.heading();
    scroll_down(&mut stage);
    let collapsed = stage.heading();
    assert!(collapsed < expanded - px(5.), "the heading went from {expanded:?} to {collapsed:?}");

    stage.within(scroll_under_collapsed_heading(), |stage| stage.wheel(-1.));

    assert_eq!(stage.heading(), collapsed);
    stage.close();
}

/// The view's name says so once Escape closes its menu.
#[gpui::test]
async fn the_views_name_says_its_menu_closed(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.window.activate_accessibility();
    stage.click("library-view");
    let expanded = |stage: &mut LibraryStage| {
        stage.window.accessible_node("Button", "Albums")["aria"]["expanded"] == true
    };
    assert!(expanded(&mut stage));

    stage.within(library_press("Close the view's menu", 0), |stage| {
        stage.window.visual.simulate_keystrokes("escape");
        stage.settle();
    });

    assert!(!expanded(&mut stage));
    stage.close();
}
