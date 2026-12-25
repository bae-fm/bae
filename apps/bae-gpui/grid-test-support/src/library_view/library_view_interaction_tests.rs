//! The view name's menu, the sort of the albums and composers, and a scroll of the albums.

use bae_gpui_bae_kit::{
    BridgeAlbumsList, BridgeComposerSortCriterion, BridgeComposerSortField, BridgeSortCriterion,
    BridgeSortDirection, BridgeSortField,
};
use bae_gpui_services::ui_store::LibraryBrowserMode::{Albums, Artists, Composers};
use bae_gpui_work_budgets::{library_albums_picked, library_press};
use gpui::{point, px, Modifiers, TestAppContext};

use super::{
    person_page_interaction_tests::people_with_albums,
    stage::{artists_by_name, composers_by_name, Fixture, LibraryStage},
};

/// The album grid, not grouped, with its albums sorted by `sort`.
fn albums_sorted<const N: usize>(
    sort: [(BridgeSortField, BridgeSortDirection); N],
) -> BridgeAlbumsList {
    let sort = sort.map(|(field, direction)| BridgeSortCriterion { field, direction }).into();
    BridgeAlbumsList::AlbumGrid { sort, group_by_artist: false }
}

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
    stage.expect_browse(&artists_by_name());
    stage.close();
}

#[gpui::test]
async fn composers_shows_the_composers(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Artists);

    choose_view(&mut stage, "menu-line-2").await;

    assert!(stage.paints("Composers") && stage.paints("Composer 000"), "{:?}", stage.words());
    stage.expect_browse(&composers_by_name());
    stage.close();
}

#[gpui::test]
async fn albums_shows_the_album_grid(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Artists);
    let reads = stage.calls("subscribe_list_count").len();

    choose_view(&mut stage, "menu-line-0").await;

    assert!(stage.shows("album-card-album-40-"), "{:?}", stage.words());
    assert_eq!(stage.calls("subscribe_list_count").len(), reads);
    stage.close();
}

#[gpui::test]
async fn direction_reverses_the_albums(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;

    stage.within(library_press("Reverse the albums' sort", 8), |stage| {
        stage.click_named("Descending");
    });

    assert!(stage.shows("album-card-album-1-"), "{:?}", stage.words());
    assert!(!stage.shows("album-card-album-40-"));
    stage.named("Date added");
    stage.named("Ascending");
    stage.expect_browse(&albums_sorted([(
        BridgeSortField::DateAdded,
        BridgeSortDirection::Ascending,
    )]));
    stage.close();
}

#[gpui::test]
async fn adding_a_criterion_adds_its_pill(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_named("Add sort criterion");

    stage.within(library_press("Add a sort criterion", 3), |stage| stage.click("menu-line-0"));

    stage.named("Title");
    stage.expect_browse(&albums_sorted([
        (BridgeSortField::DateAdded, BridgeSortDirection::Descending),
        (BridgeSortField::Title, BridgeSortDirection::Ascending),
    ]));
    // No two albums were added at one time, so the order stays.
    assert!(stage.shows("album-card-album-40-"));
    stage.close();
}

#[gpui::test]
async fn direction_reverses_the_composers(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.show_mode(Composers);
    let first = stage.painted("Composer 0");
    assert_eq!(first.first().map(String::as_str), Some("Composer 000"), "{first:?}");

    stage.within(library_press("Reverse the composers' sort", 3), |stage| {
        stage.click_named("Ascending");
    });

    let first = stage.painted("Composer 0");
    assert_eq!(first.first().map(String::as_str), Some("Composer 079"), "{first:?}");
    let field = BridgeComposerSortField::Name;
    let direction = BridgeSortDirection::Descending;
    let sort = vec![BridgeComposerSortCriterion { field, direction }];
    stage.expect_browse(&BridgeAlbumsList::Composers { sort });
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

/// List six albums in artists' groups while the grid is grouped: by date added,
/// newest first, two artists' albums and then Singer's four.
fn group_six_albums(stage: &mut LibraryStage) {
    stage.group_albums((1..=6).collect(), &[("Artist 06", 1), ("Artist 05", 1), ("Singer", 4)]);
}

#[gpui::test]
async fn group_by_artist_heads_each_artists_albums(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 6, ..Fixture::default() }, cx).await;
    group_six_albums(&mut stage);
    assert!(!stage.shows("artist-group-heading-Singer"));

    stage.within(library_press("Group the albums by artist", 4), |stage| {
        stage.click_named("Group by artist");
    });

    assert!(stage.shows("artist-group-heading-Artist 06"), "{:?}", stage.words());
    assert!(stage.shows("artist-group-heading-Singer"), "{:?}", stage.words());
    let grouped_reads = stage.calls("subscribe_list_count");
    assert!(
        grouped_reads.last().is_some_and(|read| read.contains("group_by_artist: true")),
        "{grouped_reads:?}"
    );
    stage.window.activate_accessibility();
    stage.settle();
    let checkbox = stage.window.accessible_node("CheckBox", "Group by artist");
    assert_eq!(checkbox["aria"]["toggled"], "True", "{checkbox}");
    stage.close();
}

#[gpui::test]
async fn group_by_artist_again_shows_the_flat_grid(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 6, ..Fixture::default() }, cx).await;
    group_six_albums(&mut stage);
    stage.click_named("Group by artist");
    assert!(stage.shows("artist-group-heading-Singer"), "{:?}", stage.words());

    stage.within(library_press("Show the flat grid again", 4), |stage| {
        stage.click_named("Group by artist");
    });

    assert!(!stage.shows("artist-group-heading-Singer"), "{:?}", stage.words());
    assert!(stage.shows("album-card-album-6-"), "{:?}", stage.words());
    stage.expect_browse(&albums_sorted([(
        BridgeSortField::DateAdded,
        BridgeSortDirection::Descending,
    )]));
    stage.close();
}

/// The Library of `albums` albums, which has the page of Singer.
async fn with_singers_page(albums: usize, cx: &mut TestAppContext) -> LibraryStage {
    let people = people_with_albums("Singer", "Singer");
    LibraryStage::open(Fixture { albums, people, ..Fixture::default() }, cx).await
}

/// Click `id`, which names Singer: the app reads Singer's page, which shows.
fn open_singer(stage: &mut LibraryStage, id: &'static str) {
    stage.within(library_press("Open an artist from the grid", 8), |stage| stage.click(id));

    assert_eq!(stage.calls("subscribe_person_head.set_id"), [r#""Singer""#]);
    // The page's section of albums offers the rest of them.
    assert!(stage.paints("See all"), "{:?}", stage.words());
}

#[gpui::test]
async fn heading_opens_the_artist(cx: &mut TestAppContext) {
    let mut stage = with_singers_page(6, cx).await;
    group_six_albums(&mut stage);
    stage.click_named("Group by artist");

    open_singer(&mut stage, "artist-group-heading-Singer");
    stage.close();
}

#[gpui::test]
async fn pinned_strip_opens_the_artist(cx: &mut TestAppContext) {
    let mut stage = with_singers_page(10, cx).await;
    // Oldest first: Singer's four albums, and then one album of each other artist.
    stage.click_named("Descending");
    let groups = [
        ("Singer", 4),
        ("Artist 05", 1),
        ("Artist 06", 1),
        ("Artist 07", 1),
        ("Artist 08", 1),
        ("Artist 09", 1),
        ("Artist 10", 1),
    ];
    stage.group_albums((1..=10).collect(), &groups);
    stage.click_named("Group by artist");
    // Singer's heading scrolls off, and the next artist's stays below the top.
    stage.wheel(-4.);

    open_singer(&mut stage, "artist-group-pinned-Singer");
    stage.close();
}

#[gpui::test]
async fn play_in_a_cards_menu_plays_the_releases_core_names(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.right_click("album-card-album-38-");

    stage.within(library_press("Play an album from its card's menu", 2), |stage| {
        stage.click("menu-line-0");
    });

    let asked = stage.calls("release_ids_in_browse_order");
    assert!(asked.len() == 1 && asked[0].contains("album-38"), "{asked:?}");
    assert_eq!(stage.calls("play_releases"), [r#"["release-of-album-38"]"#]);
    stage.close();
}

/// Pick the line `line` of album 38's card menu, which queues the album with `queue`.
async fn queue_from_a_cards_menu(
    line: &'static str,
    queue: &str,
    interaction: &'static str,
    cx: &mut TestAppContext,
) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.right_click("album-card-album-38-");

    stage.within(library_press(interaction, 2), |stage| stage.click(line));

    let asked = stage.calls("track_ids_of_choices");
    assert!(asked.len() == 1 && asked[0].contains("album-38"), "{asked:?}");
    let album_38 = r#"["track-38-1-1", "track-38-1-2", "track-38-1-3", "track-38-1-4"]"#;
    assert_eq!(stage.calls(queue), [album_38]);
    stage.close();
}

#[gpui::test]
async fn add_to_queue_in_a_cards_menu_adds_the_tracks_core_names(cx: &mut TestAppContext) {
    let interaction = "Add an album to the queue from its card's menu";
    queue_from_a_cards_menu("menu-line-1", "add_to_queue", interaction, cx).await;
}

#[gpui::test]
async fn add_next_in_a_cards_menu_adds_the_tracks_core_names(cx: &mut TestAppContext) {
    let interaction = "Add an album next from its card's menu";
    queue_from_a_cards_menu("menu-line-2", "add_next", interaction, cx).await;
}

#[gpui::test]
async fn command_click_sends_core_the_picked_album(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;

    stage.within(library_albums_picked(), |stage| {
        stage.click_holding("album-card-album-38-", Modifiers::control());
    });

    assert_eq!(stage.calls("album_selection.set_albums"), [r#"["album-38"]"#]);
    stage.close();
}

#[gpui::test]
async fn command_click_on_a_picked_card_sends_core_the_albums_still_picked(
    cx: &mut TestAppContext,
) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_holding("album-card-album-38-", Modifiers::control());
    stage.click_holding("album-card-album-39-", Modifiers::control());

    stage.within(library_albums_picked(), |stage| {
        stage.click_holding("album-card-album-38-", Modifiers::control());
    });

    let sent = stage.calls("album_selection.set_albums");
    assert_eq!(sent.last().map(String::as_str), Some(r#"["album-39"]"#), "{sent:?}");
    stage.close();
}

#[gpui::test]
async fn shift_click_sends_core_the_albums_between(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_holding("album-card-album-40-", Modifiers::control());

    stage.within(library_albums_picked(), |stage| {
        stage.click_holding("album-card-album-38-", Modifiers::shift());
    });

    let sent = stage.calls("album_selection.set_albums");
    let picked = r#"["album-38", "album-39", "album-40"]"#;
    assert_eq!(sent.last().map(String::as_str), Some(picked), "{sent:?}");
    stage.close();
}

#[gpui::test]
async fn a_second_play_replaces_one_still_waiting_for_its_releases(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.right_click("album-card-album-38-");
    stage.click_opening("menu-line-0");
    stage.right_click_waiting("album-card-album-39-");

    stage.within(library_press("Play another album before the first plays", 2), |stage| {
        stage.click("menu-line-0");
    });

    let asked = stage.calls("release_ids_in_browse_order");
    assert!(asked.len() == 2 && asked[1].contains("album-39"), "{asked:?}");
    assert_eq!(stage.calls("play_releases").len(), 1);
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
    let checkbox = stage.window.accessible_node("CheckBox", "Group by artist");
    assert_eq!(checkbox["aria"]["toggled"], "True", "the second stop of Tab is Group by artist");
    stage.close();
}

/// Opening another album of the same row while one is open points the album's page at it.
#[gpui::test]
async fn another_album_of_the_same_row_is_the_one_read(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    assert_eq!(stage.middle("album-card-album-40-").y, stage.middle("album-card-album-39-").y);
    stage.click_opening("album-card-album-40-");
    stage.answer_album_page(40);
    assert!(!stage.painted("Album 40 Track").is_empty(), "{:?}", stage.words());

    stage.within(library_press("Open another album of the open one's row", 5), |stage| {
        stage.click_opening("album-card-album-39-");
        stage.answer_album_page(39);
    });

    assert!(!stage.painted("Album 39 Track").is_empty(), "{:?}", stage.words());
    assert!(stage.painted("Album 40 Track").is_empty(), "{:?}", stage.words());
    let asked = stage.calls("subscribe_album_head.set_id");
    assert_eq!(asked.last().map(String::as_str), Some(r#""album-39""#), "{asked:?}");
    stage.close();
}

#[gpui::test]
async fn closing_a_scrolled_album_opens_the_heading_in_the_same_draw(cx: &mut TestAppContext) {
    // Two rows of cards, which fill less than the window.
    let mut stage = LibraryStage::open(Fixture { albums: 6, ..Fixture::default() }, cx).await;
    let expanded = stage.heading();
    let card = "album-card-album-6-";
    // A press near the card's top at rest, which the card covers at both scrolls, so no
    // hover ends as the close moves it.
    let top = stage.window.visual.debug_bounds(card).expect("the album's card shows");
    let press = point(top.center().x, top.top() + px(30.));
    let mut close = |scroll: f32| {
        stage.click_opening(card);
        stage.answer_album_page(6);
        stage.wheel(scroll);
        let scrolled = stage.heading();
        stage.window.visual.simulate_mouse_move(press, None, Modifiers::none());
        stage.settle();
        stage.work.take();
        stage.window.visual.simulate_click(press, Modifiers::none());
        stage.settle();
        let draws: usize = stage.work.take().values().map(|window| window.draws).sum();
        assert_eq!(stage.heading(), expanded);
        (scrolled, draws)
    };

    // A turn up at the top moves nothing, and leaves the pointer where the other turn does.
    let (at_top, at_top_draws) = close(1.);
    let (collapsed, collapsed_draws) = close(-3.);

    assert_eq!(at_top, expanded);
    assert!(collapsed < expanded, "the heading stays at {collapsed}");
    assert_eq!(collapsed_draws, at_top_draws);
    stage.close();
}

#[gpui::test]
async fn the_heading_is_as_tall_as_its_name_and_sort_row_need(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture { albums: 60, ..Fixture::default() }, cx).await;
    let bounds = |id, stage: &mut LibraryStage| {
        stage.window.visual.debug_bounds(id).unwrap_or_else(|| panic!("no {id}"))
    };

    // 64 above the name's 54 point line and 32 below it.
    assert_eq!(bounds("library-heading", &mut stage).size.height, px(150.));
    stage.wheel(-30.);

    // 12 above and below the sort pill, which is 6 around an arrow's 17 point box.
    let heading = bounds("library-heading", &mut stage);
    let pill = bounds("sort-pill-dateAdded", &mut stage);
    assert_eq!(heading.size.height, px(53.));
    assert_eq!((pill.top() - heading.top(), pill.size.height), (px(12.), px(29.)));
    stage.close();
}
