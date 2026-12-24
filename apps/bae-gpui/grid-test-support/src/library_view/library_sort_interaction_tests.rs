//! The sort row over the albums and the artists.

use bae_gpui_bae_kit::{BridgeArtistSummary, BridgeSortDirection, BridgeSortField};
use bae_gpui_services::ui_store::LibraryBrowserMode::Artists;
use bae_gpui_work_budgets::library_press;
use gpui::TestAppContext;

use super::stage::{people, Fixture, LibraryStage};

/// Three artists, whose album counts run against their names' order.
fn counted_artists() -> Vec<BridgeArtistSummary> {
    let mut artists = people(3, "Artist");
    for (artist, count) in artists.iter_mut().zip([5, 3, 1]) {
        artist.count_line.count = count;
    }
    artists
}

/// The first card's title is `title`: the grid's top left card.
fn top_left(stage: &mut LibraryStage) -> String {
    stage.painted("Album ").first().cloned().unwrap_or_default()
}

#[gpui::test]
async fn field_menu_sorts_by_artist(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_named("Date added");

    stage.within(library_press("Sort the albums by artist", 4), |stage| {
        stage.click_named("Artist");
    });

    // The direction stays descending, so Singer's four albums come first. The grid keeps the
    // card that was on top where it stands, so scroll back to the start.
    stage.wheel(1000.);
    let first: Vec<String> = stage.painted("Album 0").into_iter().take(4).collect();
    assert_eq!(first, ["Album 01", "Album 02", "Album 03", "Album 04"]);
    stage.close();
}

#[gpui::test]
async fn remove_drops_the_criterion(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    let slot = stage.browse.session().clone();
    stage.update(|cx| {
        let slot = slot.read(cx).albums().0.clone();
        let mut sort = slot.read(cx).sort().clone();
        sort.replace(BridgeSortField::DateAdded, BridgeSortField::Artist).unwrap();
        sort.add(BridgeSortField::DateAdded);
        sort.set_direction(BridgeSortField::DateAdded, BridgeSortDirection::Descending).unwrap();
        slot.update(cx, |slot, cx| slot.set_sort(sort, |error, _| panic!("{error}"), cx));
    });
    stage.wheel(1000.);
    assert_eq!(top_left(&mut stage), "Album 04");

    stage.within(library_press("Remove a sort criterion", 11), |stage| {
        // The first pill's, of the artist.
        let painted = stage.window.painted_elements();
        let at = painted
            .iter()
            .find(|(_, name, _)| name == "Remove sort criterion")
            .expect("two pills can be removed")
            .2
            .center();
        stage.window.visual.simulate_click(at, gpui::Modifiers::none());
        stage.settle();
    });

    // By date added alone, newest first.
    stage.wheel(1000.);
    assert_eq!(top_left(&mut stage), "Album 40");
    assert!(!stage.paints("Artist"), "{:?}", stage.words());
    stage.close();
}

async fn artists_stage(cx: &mut TestAppContext) -> LibraryStage {
    let fixture = Fixture { artists: counted_artists(), ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    stage.show_mode(Artists);
    stage
}

#[gpui::test]
async fn direction_reverses_the_artists(cx: &mut TestAppContext) {
    let mut stage = artists_stage(cx).await;

    stage.within(library_press("Reverse the artists' sort", 3), |stage| {
        stage.click_named("Ascending");
    });

    assert_eq!(stage.painted("Artist 0"), ["Artist 002", "Artist 001", "Artist 000"]);
    stage.close();
}

#[gpui::test]
async fn field_menu_sorts_artists_by_count(cx: &mut TestAppContext) {
    let mut stage = artists_stage(cx).await;
    stage.click_named("Name");

    stage.within(library_press("Sort the artists by album count", 3), |stage| {
        stage.click_named("Albums");
    });

    assert_eq!(stage.painted("Artist 0"), ["Artist 002", "Artist 001", "Artist 000"]);
    stage.close();
}
