//! The view name's menu, the sort of the albums and composers, and a scroll of the albums.

use bae_gpui_services::ui_store::LibraryBrowserMode::{Albums, Artists, Composers};
use bae_gpui_work_budgets::library_press;
use gpui::TestAppContext;

use super::stage::{Fixture, LibraryStage};

/// Choose line `line` of the view name's menu.
async fn choose_view(stage: &mut LibraryStage, line: &'static str) {
    stage.click("library-view");
    stage.within(library_press("Choose a view in the view's menu", 4), |stage| stage.click(line));
}

#[gpui::test]
async fn artists_shows_the_artists(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;

    choose_view(&mut stage, "menu-line-1").await;

    assert!(stage.paints("Artists") && stage.paints("Artist 000"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn composers_shows_the_composers(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Artists);

    choose_view(&mut stage, "menu-line-2").await;

    assert!(stage.paints("Composers") && stage.paints("Composer 000"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn albums_shows_the_album_grid(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Artists);
    let reads = stage.calls("subscribe_albums_list_count").len();

    choose_view(&mut stage, "menu-line-0").await;

    assert!(stage.shows("album-card-album-40-"), "{:?}", stage.words());
    assert_eq!(stage.calls("subscribe_albums_list_count").len(), reads);
    stage.close();
}

#[gpui::test]
async fn direction_reverses_the_albums(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;

    stage.within(library_press("Reverse the albums' sort", 8), |stage| {
        stage.click_named("Descending");
    });

    // The grid keeps the card that was on top where it stands, so scroll back to the start.
    stage.wheel(1000.);
    assert!(stage.shows("album-card-album-1-"), "{:?}", stage.words());
    assert!(!stage.shows("album-card-album-40-"));
    stage.named("Date added");
    stage.close();
}

#[gpui::test]
async fn adding_a_criterion_adds_its_pill(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_named("Add sort criterion");

    stage.within(library_press("Add a sort criterion", 3), |stage| stage.click("menu-line-0"));

    stage.named("Title");
    // No two albums were added at one time, so the order stays.
    assert!(stage.shows("album-card-album-40-"));
    stage.close();
}

#[gpui::test]
async fn direction_reverses_the_composers(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Composers);

    stage.within(library_press("Reverse the composers' sort", 3), |stage| {
        stage.click_named("Ascending");
    });

    let first = stage.painted("Composer 0");
    assert_eq!(first.first().map(String::as_str), Some("Composer 079"), "{first:?}");
    stage.close();
}

#[gpui::test]
async fn scroll_collapses_the_heading(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    let expanded = stage.heading();

    // The pointer comes over the grid, which scrolls and reads the rows then in view.
    stage.within(library_press("Scroll the albums", 2), |stage| stage.wheel(-20.));

    assert!(stage.heading() < expanded);
    assert!(!stage.shows("album-card-album-40-"));
    stage.close();
}

#[gpui::test]
async fn a_screen_reader_reads_the_heading_then_the_view(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 2, ..Fixture::default() }, cx).await;
    stage.show_mode(Albums);
    stage.window.activate_accessibility();
    stage.settle();

    let read: Vec<(String, String)> = stage
        .window
        .read_in_order()
        .iter()
        .filter_map(|node| {
            let role = node["aria"]["role"].as_str()?;
            let name = node["aria"]["label"].as_str()?;
            Some((role.to_owned(), name.to_owned()))
        })
        .collect();

    let heading: Vec<(&str, &str)> =
        read.iter().take(4).map(|(role, name)| (role.as_str(), name.as_str())).collect();
    assert_eq!(
        heading,
        [
            ("Button", "Albums"),
            ("CheckBox", "Group by artist"),
            ("Button", "Date added"),
            ("Button", "Descending"),
        ],
        "{read:?}"
    );

    stage.window.shortcut("tab");
    stage.window.shortcut("tab");
    stage.window.press_space();
    stage.settle();
    let session = stage.browse.session().clone();
    let grouped = stage.window.visual.update(|_, cx| session.read(cx).albums_grouped_by_artist());
    assert!(grouped, "the second stop of Tab is Group by artist");
    stage.close();
}
