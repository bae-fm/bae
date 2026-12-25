//! The person picks a person in the artists or the composers list, and goes back to the list.

use bae_gpui_bae_kit::{BridgeArtistSummary, BridgeComposerSummary};
use bae_gpui_work_budgets::{clear_person_pick, pick_person_in_list};
use gpui::{point, px, TestAppContext};

use crate::people_window::{artists, composers, Listed, PeopleWindow, SIZE};

fn listed() -> Listed {
    Listed { artists: artists(5), composers: composers(5), ..Default::default() }
}

fn selected_artist(window: &PeopleWindow) -> Option<String> {
    window.read(|cx| window.session.read(cx).selected_artist_id().map(str::to_owned))
}

fn selected_composer(window: &PeopleWindow) -> Option<String> {
    window.read(|cx| window.session.read(cx).selected_composer_id().map(str::to_owned))
}

/// Each row whose name starts with `noun`, as a screen reader reads it, and whether it reads as
/// selected.
fn rows_read(window: &mut PeopleWindow, noun: &str) -> Vec<(String, bool)> {
    window
        .tree()
        .iter()
        .filter(|node| node["aria"]["role"] == "Button")
        .filter_map(|node| {
            let name = node["aria"]["label"].as_str()?;
            let selected = node["aria"]["selected"] == true;
            name.starts_with(&format!("{noun} ")).then(|| (name.to_owned(), selected))
        })
        .collect()
}

/// The rows of [`listed`]'s people called `noun`, of which row `picked` is selected.
fn rows_picked(noun: &str, picked: usize) -> Vec<(String, bool)> {
    (0..5).map(|number| (format!("{noun} {number:03}"), number == picked)).collect()
}

#[gpui::test]
async fn picked_artist_shows_their_page(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("Artists"), ["Artists"], "the card names the view");

    window.click_within("Artist 002", pick_person_in_list("pick_artist_in_list"));

    assert_eq!(selected_artist(&window).as_deref(), Some("artist-2"));
    assert_eq!(*window.built.borrow(), ["artist-2"]);
    assert_eq!(window.painted("Page of"), ["Page of artist-2"]);
    assert!(window.painted("Artists").is_empty());
    // The person's page draws its own card, so the view gives it the whole pane beside the list.
    // The pane ends with the Library's column, which is 1240 points wide in the middle of the
    // wider window.
    let page = window.input.visual.debug_bounds("picked-page").expect("the page is painted");
    assert_eq!(page.bottom_right(), point((SIZE.width + px(1240.)) / 2., SIZE.height));
}

#[gpui::test]
async fn picked_composer_shows_their_page(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeComposerSummary>();
    assert_eq!(window.painted("Composers"), ["Composers"]);

    window.click_within("Composer 001", pick_person_in_list("pick_composer_in_list"));

    assert_eq!(selected_composer(&window).as_deref(), Some("composer-1"));
    assert_eq!(*window.built.borrow(), ["composer-1"]);
    assert_eq!(window.painted("Page of"), ["Page of composer-1"]);
    assert_eq!(rows_read(&mut window, "Composer"), rows_picked("Composer", 1));
}

#[gpui::test]
async fn back_clears_the_pick(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 002");
    window.click(row);
    assert_eq!(window.painted("Page of"), ["Page of artist-2"]);

    window.click_within("Back to Artists", clear_person_pick());

    assert_eq!(selected_artist(&window), None);
    assert!(window.painted("Page of").is_empty());
    assert_eq!(window.painted("Artists"), ["Artists"]);
    assert!(!window.painted("Artist ").is_empty());
}

#[gpui::test]
async fn each_row_is_a_button_read_in_order_with_the_pick_selected(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 002");
    window.click(row);

    assert_eq!(rows_read(&mut window, "Artist"), rows_picked("Artist", 2));
}

#[gpui::test]
async fn a_row_answers_the_keyboard(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 001");
    window.click(row);
    window.input.shortcut("tab");
    window.settle();
    window.counter.take();
    window.input.press_space();
    window.settle();

    pick_person_in_list("pick_artist_by_keyboard")
        .check(&window.counter.take())
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(selected_artist(&window).as_deref(), Some("artist-2"));
    assert_eq!(window.painted("Page of"), ["Page of artist-2"]);
}
