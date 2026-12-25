//! Spec, §2.1: the title bar's search field takes the keys from *Search* in the View menu or a
//! click, its results show in a card under the field, and a result opens in the Library: an
//! album or a track in the album grid, and a person or a work on its page. The Mac's
//! `SearchInteractionTests`.

use bae_gpui_app_host::{people_fixtures::WORK, FakeApp};
use bae_gpui_bae_kit::BridgeAlbumDetailRequest;
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_work_budgets::{
    focus_search_from_view_menu, open_search_album, open_search_page, replace_search_with_space,
    show_section,
};
use gpui::TestAppContext;

use super::{
    album, answer_album_page, artist, composer, draws, expect_dismissed_search, field_has_keys,
    focus_field, middle, open, open_in, search, searches, shows_open_album, track, type_and_answer,
    work, Found, ARTIST, COMPOSER,
};
use crate::main_window::app_stage::{
    card, cards, choose, paints, redraw, times_painted, FIRST_ALBUM, PAGE_WINDOW_SIZE,
};

/// Whether no card the grid draws stands above the card of album `number`.
fn in_top_row(app: &mut FakeApp, number: usize) -> bool {
    let drawn = cards(app);
    let picked = card(app, number).expect("the album's card is drawn");
    drawn.iter().all(|other| picked.top() <= other.top())
}

#[gpui::test]
async fn view_menu_search_focuses_the_field(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    assert!(!field_has_keys(&mut app));
    choose(&mut app, "View", "Search", focus_search_from_view_menu());
    assert!(searches(&app).is_empty());
    assert!(field_has_keys(&mut app));
    // So what is typed searches.
    type_and_answer(&mut app, "A", "A", 1, Found::default().results());
    app.settle().unwrap();
    assert_eq!(searches(&app), ["A"]);
    app.finish();
}

#[gpui::test]
async fn click_focuses_the_field(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    assert!(!field_has_keys(&mut app));
    focus_field(&mut app);
    assert!(field_has_keys(&mut app));
    assert!(searches(&app).is_empty());
    type_and_answer(&mut app, "A", "A", 1, Found::default().results());
    app.settle().unwrap();
    assert_eq!(searches(&app), ["A"]);
    app.finish();
}

#[gpui::test]
async fn typing_shows_the_results(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let found = Found { albums: vec![album(40)], tracks: vec![track(40, 50)], ..Found::default() };
    let headings = times_painted(&mut app, "Albums");
    search(&mut app, "Album 4", found.results());
    assert_eq!(times_painted(&mut app, "Albums"), headings + 1, "the card heads its albums");
    assert!(draws(&mut app, "search-album-album-40"));
    assert!(draws(&mut app, "search-track-track-40-1-50"));
    assert!(paints(&mut app, "Tracks"));
    assert!(!paints(&mut app, "No matches"));
    app.finish();
}

#[gpui::test]
async fn typing_nothing_to_find_shows_no_matches(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, "zzz", Found::default().results());
    assert!(paints(&mut app, "No matches"));
    assert!(!paints(&mut app, "Tracks"));
    app.finish();
}

#[gpui::test]
async fn replacing_the_text_with_a_space_hides_the_results(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, "Album 40", Found { albums: vec![album(40)], ..Found::default() }.results());
    let before = app.host.line.calls().len();
    app.counted(replace_search_with_space(), |app| {
        app.window.shortcut("ctrl-a");
        app.window.type_text(" ");
    });
    assert!(!draws(&mut app, "search-album-album-40"));
    let mut asked = app.host.line.calls().split_off(before);
    // A `.next` is the open read pulling core's answer, which the app does not ask for.
    asked.retain(|call| !call.name.ends_with(".next"));
    assert_eq!(asked, [RecordedCall::new("subscribe_library_search.set_query", "")]);
    app.finish();
}

/// Presses the row `row` of album `number`, whose page core then answers.
fn pick_album(app: &mut FakeApp, row: &'static str, number: usize) {
    app.counted(open_search_album(), |app| {
        app.window.click(row);
        answer_album_page(app, number, None);
    });
}

#[gpui::test]
async fn picked_album_opens_in_the_grid(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    assert!(!paints(&mut app, "Album 40"), "the album is below the window");
    search(&mut app, "Album 40", Found { albums: vec![album(40)], ..Found::default() }.results());
    pick_album(&mut app, "search-album-album-40", 40);
    assert!(shows_open_album(&mut app, "Album 40"));
    assert!(in_top_row(&mut app, 40));
    assert_eq!(
        app.host.line.arguments("subscribe_album_head.set_id"),
        [format!("{:?}", "album-40")]
    );
    expect_dismissed_search(&mut app, "Album 40", "search-album-album-40");
    // The page draws the tracks it has room for, and this window ends above them.
    app.window.resize(PAGE_WINDOW_SIZE);
    app.settle().unwrap();
    assert!(paints(&mut app, "Album 40 Track 1-01"));
    app.finish();
}

#[gpui::test]
async fn picked_album_opens_from_right_to_left(_cx: &mut TestAppContext) {
    let mut app = open_in("he", |_| {}).await;
    search(&mut app, "Album 40", Found { albums: vec![album(40)], ..Found::default() }.results());
    let row = middle(&mut app, "search-album-album-40");
    let width = app.window.visual.update(|window, _| window.viewport_size().width);
    assert!(row.x < width / 2., "the field and its card are at the window's left");
    pick_album(&mut app, "search-album-album-40", 40);
    assert!(shows_open_album(&mut app, "Album 40"));
    expect_dismissed_search(&mut app, "Album 40", "search-album-album-40");
    app.finish();
}

#[gpui::test]
async fn picked_album_opens_from_import(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    app.interaction(show_section(), |window| window.click("section-tab-importing"));
    search(&mut app, "Album 2", Found { albums: vec![album(2)], ..Found::default() }.results());
    pick_album(&mut app, "search-album-album-2", 2);
    app.window.activate_accessibility();
    redraw(&mut app);
    assert_eq!(app.window.accessible_node("Tab", "Library")["aria"]["selected"], true);
    assert_eq!(
        app.host.line.arguments("subscribe_album_head.set_id"),
        [format!("{:?}", "album-2")]
    );
    assert!(shows_open_album(&mut app, "Album 2"));
    assert!(paints(&mut app, FIRST_ALBUM), "the grid stays at its top");
    expect_dismissed_search(&mut app, "Album 2", "search-album-album-2");
    app.finish();
}

#[gpui::test]
async fn picked_track_is_scrolled_into_view(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let query = "Track 1-50";
    search(&mut app, query, Found { tracks: vec![track(40, 50)], ..Found::default() }.results());
    app.counted(open_search_album(), |app| {
        app.window.click("search-track-track-40-1-50");
        answer_album_page(app, 40, Some(50));
    });
    let row = app.window.visual.debug_bounds("album-track-track-40-1-50");
    let height = app.window.visual.update(|window, _| window.viewport_size().height);
    let row = row.expect("the track's row is drawn");
    assert!(row.top() >= gpui::px(0.) && row.bottom() <= height, "{row:?} in {height:?}");
    let request = BridgeAlbumDetailRequest {
        album_id: "album-40".into(),
        chosen_release_id: Some("release-40".into()),
        track_id: Some("track-40-1-50".into()),
    };
    let asked = app.host.line.arguments("subscribe_album_track_list.set_id");
    assert!(asked.contains(&format!("{request:?}")), "{asked:?}");
    expect_dismissed_search(&mut app, query, "search-track-track-40-1-50");
    app.finish();
}

/// Searches for `found`, the only result, presses its row `row`, and expects the page that
/// says `name` in place of the grid, whose `reads` the app points once each at the page's id,
/// which the fake records as `id`.
async fn picked_result_opens_its_page(
    found: Found,
    row: &'static str,
    name: &str,
    id: &str,
    reads: &[&str],
) {
    let mut app = open(|_| {}).await;
    search(&mut app, name, found.results());
    app.counted(open_search_page(), |app| app.window.click(row));
    assert!(!paints(&mut app, FIRST_ALBUM), "the page stands in place of the grid");
    assert!(paints(&mut app, name));
    assert!(draws(&mut app, "library-back"));
    for read in reads {
        assert_eq!(app.host.line.arguments(&format!("{read}.set_id")), [id], "{read}");
    }
    expect_dismissed_search(&mut app, name, row);
    app.finish();
}

#[gpui::test]
async fn picked_artist_opens_their_page(_cx: &mut TestAppContext) {
    let found = Found { artists: vec![artist()], ..Found::default() };
    let reads = ["subscribe_person_head"];
    let id = format!("{:?}", "guest");
    picked_result_opens_its_page(found, "search-artist-guest", ARTIST, &id, &reads).await;
}

#[gpui::test]
async fn picked_composer_opens_their_page(_cx: &mut TestAppContext) {
    let found = Found { composers: vec![composer()], ..Found::default() };
    let reads = ["subscribe_person_head"];
    let row = "search-composer-composer";
    let id = format!("{:?}", "composer");
    picked_result_opens_its_page(found, row, COMPOSER, &id, &reads).await;
}

#[gpui::test]
async fn picked_work_opens_its_page(_cx: &mut TestAppContext) {
    let found = Found { works: vec![work()], ..Found::default() };
    let reads = [
        "subscribe_work_head",
        "subscribe_work_parts",
        "subscribe_work_releases",
        "subscribe_work_tracks",
        "subscribe_work_sections",
    ];
    picked_result_opens_its_page(found, "search-work-work-0", WORK, "work-0", &reads).await;
}
