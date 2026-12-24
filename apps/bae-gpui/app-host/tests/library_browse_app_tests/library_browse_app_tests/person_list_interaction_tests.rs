//! The person picks a person in the artists or the composers list, and goes back to the list.

use bae_gpui_bae_kit::{BridgeArtistSummary, BridgeComposerSummary};
use bae_gpui_work_budgets::{clear_person_pick, pick_person_in_list, WorkBudget};
use gpui::{Modifiers, TestAppContext};

use crate::people_window::{artists, composers, Listed, PeopleWindow};

fn listed() -> Listed {
    Listed { artists: artists(5), composers: composers(5), ..Default::default() }
}

fn selected_artist(window: &PeopleWindow) -> Option<String> {
    window.read(|cx| window.session.read(cx).selected_artist_id().map(str::to_owned))
}

fn selected_composer(window: &PeopleWindow) -> Option<String> {
    window.read(|cx| window.session.read(cx).selected_composer_id().map(str::to_owned))
}

/// Click the button named `name` and check the work it takes against `budget`.
fn click_within(window: &mut PeopleWindow, name: &str, budget: WorkBudget) {
    let at = window.middle(name);
    window.counter.take();
    window.input.visual.simulate_click(at, Modifiers::none());
    window.settle();
    budget.check(&window.counter.take()).unwrap_or_else(|error| panic!("{error}"));
}

#[gpui::test]
async fn picked_artist_shows_their_page(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("Artists"), ["Artists"], "the card names the view");

    click_within(&mut window, "Artist 002", pick_person_in_list("pick_artist_in_list"));

    assert_eq!(selected_artist(&window).as_deref(), Some("artist-2"));
    assert_eq!(*window.built.borrow(), ["artist-2"]);
    assert_eq!(window.painted("Page of"), ["Page of artist-2"]);
    assert!(window.painted("Artists").is_empty());
}

#[gpui::test]
async fn picked_composer_shows_their_page(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeComposerSummary>();
    assert_eq!(window.painted("Composers"), ["Composers"]);

    click_within(&mut window, "Composer 001", pick_person_in_list("pick_composer_in_list"));

    assert_eq!(selected_composer(&window).as_deref(), Some("composer-1"));
    assert_eq!(*window.built.borrow(), ["composer-1"]);
    assert_eq!(window.painted("Page of"), ["Page of composer-1"]);
}

#[gpui::test]
async fn back_clears_the_pick(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 002");
    window.click(row);

    click_within(&mut window, "Back to Artists", clear_person_pick());

    assert_eq!(selected_artist(&window), None);
    assert!(window.painted("Page of").is_empty());
    assert_eq!(window.painted("Artists"), ["Artists"]);
}

#[gpui::test]
async fn each_row_is_a_button_read_in_order_with_the_pick_selected(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 002");
    window.click(row);

    let rows: Vec<(String, bool)> = window
        .tree()
        .iter()
        .filter(|node| node["aria"]["role"] == "Button")
        .filter_map(|node| {
            let name = node["aria"]["label"].as_str()?;
            let selected = node["aria"]["selected"] == true;
            name.starts_with("Artist ").then(|| (name.to_owned(), selected))
        })
        .collect();

    let expected: Vec<(String, bool)> =
        (0..5).map(|number| (format!("Artist {number:03}"), number == 2)).collect();
    assert_eq!(rows, expected);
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
