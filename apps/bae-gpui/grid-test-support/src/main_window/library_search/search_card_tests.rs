//! Spec, §2.1 and §1.1: what hides the search's card, what a track in it does beside opening,
//! what a failed search says, and what a screen reader reads of it.

use std::num::NonZeroU32;

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeError, BridgeStars, BridgeTrackList, BridgeTrackRating,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{
    add_search_picks_to_queue, answer_dismissed_search, click_back_into_search,
    click_in_search_results, click_search_field_with_results, close_search_alert, dismiss_search,
    dismiss_search_from_field, extend_search_picks, focus_search_by_click, open_search_album,
    open_search_track_menu, pick_search_track, search_typed, WorkBudget,
};
use gpui::{point, px, Bounds, Modifiers, MouseButton, Pixels, Point, TestAppContext};

use super::{
    album, answer_album_page, draws, field_bounds, field_has_keys, field_text, focus_field, middle,
    open, open_in, pause_typing, search, searches, shows_open_album, track, type_and_answer, Found,
};
use crate::main_window::app_stage::{at, bounds_of, click, paints, redraw, FIRST_ALBUM};

const QUERY: &str = "Album 40";
const ROW: &str = "search-album-album-40";

/// A place in the grid that the card does not cover.
const IN_GRID: Point<Pixels> = point(px(200.), px(420.));

/// A place in the grid's left margin, which has nothing to press.
const IN_MARGIN: Point<Pixels> = point(px(4.), px(420.));

fn album_found() -> Found {
    Found { albums: vec![album(40)], ..Found::default() }
}

#[gpui::test]
async fn escape_hides_the_card_and_focus_shows_it_again(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let field = at(&mut app, "Search");
    search(&mut app, QUERY, album_found().results());
    app.counted(dismiss_search(), |app| app.window.shortcut("escape"));
    assert!(!draws(&mut app, ROW));
    assert_eq!(field_text(&mut app), QUERY, "the field keeps its text");
    app.counted(focus_search_by_click(), |app| click(&mut app.window, field));
    assert!(draws(&mut app, ROW));
    assert_eq!(searches(&app), [QUERY], "the card shows with no new read");
    app.finish();
}

#[gpui::test]
async fn a_rated_track_is_one_button_that_says_its_rating(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let mut rated = track(40, 1);
    rated.track.rating = BridgeTrackRating::Stars { mine: Some(BridgeStars::Five) };
    search(&mut app, QUERY, Found { tracks: vec![rated], ..Found::default() }.results());
    let saying: Vec<_> = app
        .window
        .painted_elements()
        .into_iter()
        .filter(|(_, said, _)| said.ends_with("5 of 5 stars"))
        .map(|(role, said, _)| (role, said))
        .collect();
    let name = "Album 40 Track 1-01, Mara Quill, Album 40, 3:00, 5 of 5 stars";
    assert_eq!(saying, [(Role::Button, name.to_owned())]);
    app.finish();
}

#[gpui::test]
async fn a_found_album_writes_its_year_in_the_locales_digits(_cx: &mut TestAppContext) {
    let mut app = open_in("fa", |_| {}).await;
    search(&mut app, QUERY, album_found().results());
    let painted = app.window.painted_texts();
    assert!(painted.iter().any(|(text, _)| text == "Mara Quill (۱۹۹۰)"), "{painted:?}");
    app.finish();
}

#[gpui::test]
async fn a_found_album_sets_its_year_off_as_its_language_does(_cx: &mut TestAppContext) {
    let mut app = open_in("ja", |_| {}).await;
    search(&mut app, QUERY, album_found().results());
    let painted = app.window.painted_texts();
    assert!(painted.iter().any(|(text, _)| text == "Mara Quill（1990）"), "{painted:?}");
    app.finish();
}

mod only_a_click_outside_hides_the_results {
    use super::*;

    #[gpui::test]
    async fn on_an_album_outside(_cx: &mut TestAppContext) {
        let mut app = open(|_| {}).await;
        let tile = at(&mut app, FIRST_ALBUM);
        search(&mut app, QUERY, album_found().results());
        app.counted(open_search_album(), |app| {
            click(&mut app.window, tile);
            answer_album_page(app, 1, None);
        });
        assert!(!draws(&mut app, ROW));
        assert!(shows_open_album(&mut app, FIRST_ALBUM));
        app.finish();
    }

    #[gpui::test]
    async fn on_a_heading_in_the_card(_cx: &mut TestAppContext) {
        let mut app = open(|_| {}).await;
        search(&mut app, QUERY, album_found().results());
        // The card paints over the window, so its heading, which is as wide as the card, comes last.
        let heading = bounds_of(&mut app, "Albums");
        let heading = point(heading.left() + ThemeSpace::RELATED, heading.center().y);
        // Left of the field, where the card alone keeps a press.
        assert!(heading.x < field_bounds(&mut app).left());
        click_keeping_results(&mut app, heading, click_in_search_results());
        app.finish();
    }

    #[gpui::test]
    async fn on_the_fields_edge(_cx: &mut TestAppContext) {
        let mut app = open(|_| {}).await;
        search(&mut app, QUERY, album_found().results());
        let field = field_bounds(&mut app);
        // On the magnifying glass before the field's text, above the card.
        let glass = point(field.left() - ThemeSpace::RELATED - px(4.), field.center().y);
        click_keeping_results(&mut app, glass, click_search_field_with_results());
        app.finish();
    }
}

/// Presses `position` while the card shows the results, and expects them to stay and core to get
/// no call.
fn click_keeping_results(app: &mut FakeApp, position: Point<Pixels>, budget: WorkBudget) {
    let calls = app.host.line.calls();
    app.counted(budget, |app| click(&mut app.window, position));
    assert!(draws(app, ROW), "the results still show");
    assert_eq!(app.host.line.calls(), calls);
}

#[gpui::test]
async fn click_on_the_fields_end_keeps_the_results_from_right_to_left(_cx: &mut TestAppContext) {
    let mut app = open_in("he", |_| {}).await;
    search(&mut app, QUERY, album_found().results());
    let field = field_bounds(&mut app);
    // The field reads from the right, so it ends at its left.
    let end = point(field.left() + px(8.), field.center().y);
    click_keeping_results(&mut app, end, click_search_field_with_results());
    assert!(field_has_keys(&mut app));
    app.finish();
}

#[gpui::test]
async fn typing_on_shows_the_hidden_results_again(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let before = at(&mut app, FIRST_ALBUM).y;
    search(&mut app, QUERY, album_found().results());
    app.counted(dismiss_search(), |app| app.window.wheel(IN_GRID, point(0., -2.)));
    assert!(!draws(&mut app, ROW));
    assert!(at(&mut app, FIRST_ALBUM).y < before, "the grid scrolled");
    let next = "Album 400";
    app.counted(search_typed(1), |app| type_and_answer(app, "0", next, 2, album_found().results()));
    assert!(draws(&mut app, ROW), "the answer for the new text shows the card");
    assert_eq!(searches(&app), [QUERY, next], "the field kept the keys");
    app.finish();
}

#[gpui::test]
async fn deleting_a_typed_letter_shows_the_hidden_results_again(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, album_found().results());
    app.counted(dismiss_search(), |app| app.window.wheel(IN_GRID, point(0., -2.)));
    app.counted(search_typed(1), |app| app.window.type_text("0"));
    assert!(!draws(&mut app, ROW), "the results do not answer the text");
    app.counted(search_typed(1), |app| app.window.shortcut("backspace"));
    assert!(draws(&mut app, ROW));
    app.counted(search_typed(0), pause_typing);
    assert!(draws(&mut app, ROW), "core delivers nothing for the query it already reads");
    assert_eq!(searches(&app), [QUERY, QUERY]);
    app.finish();
}

#[gpui::test]
async fn returning_to_the_standing_query_shows_its_answer(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, album_found().results());
    app.counted(dismiss_search(), |app| app.window.wheel(IN_GRID, point(0., -2.)));
    app.counted(search_typed(1), |app| app.window.type_text("0"));
    app.counted(search_typed(1), |app| {
        pause_typing(app);
        app.window.type_text("1");
        let found = Found { albums: vec![album(39)], ..Found::default() };
        app.host.opened_library().search().answer("Album 400", 2, found.results());
    });
    assert!(!draws(&mut app, "search-album-album-39"));
    app.counted(search_typed(1), |app| app.window.shortcut("backspace"));
    assert!(draws(&mut app, "search-album-album-39"));
    app.counted(search_typed(0), pause_typing);
    assert!(draws(&mut app, "search-album-album-39"));
    assert_eq!(searches(&app), [QUERY, "Album 400", "Album 400"]);
    app.finish();
}

#[gpui::test]
async fn typing_on_keeps_the_results_until_the_new_ones_arrive(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, album_found().results());
    app.counted(search_typed(1), |app| app.window.type_text("0"));
    assert!(draws(&mut app, ROW), "the last results stay while the text waits");
    app.counted(search_typed(0), |app| {
        pause_typing(app);
        let next = Found { albums: vec![album(39)], ..Found::default() };
        app.host.opened_library().search().answer("Album 400", 2, next.results());
    });
    assert!(!draws(&mut app, ROW));
    assert!(draws(&mut app, "search-album-album-39"));
    app.finish();
}

/// Has the card show results, types one more letter, has the person dismiss the card with
/// `dismiss` before core answers the new text, and has core answer. No card shows until the
/// field takes the keys back, by a click within `back`.
async fn expect_late_answer_to_wait(dismiss: impl FnOnce(&mut FakeApp), back: WorkBudget) {
    let mut app = open(|_| {}).await;
    let field = at(&mut app, "Search");
    search(&mut app, QUERY, album_found().results());
    app.counted(search_typed(1), |app| app.window.type_text("0"));
    dismiss(&mut app);
    let next = "Album 400";
    app.counted(answer_dismissed_search(), |app| {
        pause_typing(app);
        let found = Found { albums: vec![album(39)], ..Found::default() };
        app.host.opened_library().search().answer(next, 2, found.results());
    });
    assert!(!draws(&mut app, ROW) && !draws(&mut app, "search-album-album-39"));
    app.counted(back, |app| click(&mut app.window, field));
    assert!(draws(&mut app, "search-album-album-39"));
    assert!(!draws(&mut app, ROW));
    assert_eq!(searches(&app), [QUERY, next], "the card shows with no new read");
    app.finish();
}

mod late_results_wait_for_the_keyboard {
    use super::*;

    #[gpui::test]
    async fn after_a_click_outside(_cx: &mut TestAppContext) {
        let press = |app: &mut FakeApp| {
            app.counted(dismiss_search_from_field(), |app| click(&mut app.window, IN_MARGIN));
        };
        expect_late_answer_to_wait(press, click_back_into_search()).await;
    }

    #[gpui::test]
    async fn after_escape(_cx: &mut TestAppContext) {
        let escape = |app: &mut FakeApp| {
            app.counted(dismiss_search(), |app| app.window.shortcut("escape"));
        };
        expect_late_answer_to_wait(escape, focus_search_by_click()).await;
    }
}

#[gpui::test]
async fn an_answer_updates_the_card_while_a_result_has_the_keys(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, Found { tracks: vec![track(40, 1)], ..Found::default() }.results());
    app.counted(search_typed(1), |app| app.window.type_text("0"));
    let row = middle(&mut app, "search-track-track-40-1-1");
    app.counted(pick_search_track(), |app| {
        app.window.visual.simulate_click(row, Modifiers::control())
    });
    app.counted(search_typed(0), |app| {
        pause_typing(app);
        let next = Found { albums: vec![album(39)], ..Found::default() };
        app.host.opened_library().search().answer("Album 400", 2, next.results());
    });
    assert!(draws(&mut app, "search-album-album-39"));
    app.window.type_text("x");
    assert_eq!(field_text(&mut app), "Album 400", "the result had the keys");
    app.finish();
}

fn right_click(app: &mut FakeApp, position: Point<Pixels>) {
    let visual = &mut app.window.visual;
    visual.simulate_mouse_down(position, MouseButton::Right, Modifiers::none());
    visual.simulate_mouse_up(position, MouseButton::Right, Modifiers::none());
    app.settle().unwrap();
}

#[gpui::test]
async fn press_outside_a_tracks_menu_closes_the_menu_alone(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, Found { tracks: vec![track(40, 1)], ..Found::default() }.results());
    let row = middle(&mut app, "search-track-track-40-1-1");
    app.counted(open_search_track_menu(), |app| right_click(app, row));
    assert!(paints(&mut app, "Play next"));
    app.counted(dismiss_search(), |app| click(&mut app.window, IN_GRID));
    assert!(!paints(&mut app, "Play next"), "the menu closed");
    assert!(draws(&mut app, "search-track-track-40-1-1"), "the card stays");
    app.finish();
}

#[gpui::test]
async fn ctrl_and_shift_pick_tracks_that_the_menu_acts_on(_cx: &mut TestAppContext) {
    let picked = ["track-40-1-1", "track-40-1-2", "track-40-1-3"];
    let mut app = open(|library| {
        library.track_lists.range = Some(Ok(picked.map(String::from).to_vec()));
        library.queue_add = Some(Ok(NonZeroU32::new(3)));
    })
    .await;
    let tracks = vec![track(40, 1), track(40, 2), track(40, 3)];
    search(&mut app, QUERY, Found { tracks, ..Found::default() }.results());
    let first = middle(&mut app, "search-track-track-40-1-1");
    let last = middle(&mut app, "search-track-track-40-1-3");
    app.counted(pick_search_track(), |app| {
        app.window.visual.simulate_click(first, Modifiers::control())
    });
    app.counted(extend_search_picks(), |app| {
        app.window.visual.simulate_click(last, Modifiers::shift())
    });
    assert!(draws(&mut app, "search-track-track-40-1-3"), "a pick opens no result");
    app.counted(open_search_track_menu(), |app| right_click(app, last));
    assert!(paints(&mut app, "Play 3 tracks"));
    let queue = at(&mut app, "Add to queue");
    app.counted(add_search_picks_to_queue(), |app| click(&mut app.window, queue));
    let added = app.host.line.arguments("add_picked_to_queue");
    let list = BridgeTrackList::Search { query: QUERY.into() };
    assert_eq!(added, [format!("{list:?}, {picked:?}")]);
    assert_eq!(searches(&app), [QUERY]);
    app.finish();
}

#[gpui::test]
async fn press_in_an_alert_leaves_the_card(_cx: &mut TestAppContext) {
    let mut app = open(|library| {
        library.queue_add = Some(Err(BridgeError::internal("The queue is unwritable")));
    })
    .await;
    search(&mut app, QUERY, Found { tracks: vec![track(40, 1)], ..Found::default() }.results());
    let row = middle(&mut app, "search-track-track-40-1-1");
    app.counted(open_search_track_menu(), |app| right_click(app, row));
    let queue = at(&mut app, "Add to queue");
    app.counted(add_search_picks_to_queue(), |app| click(&mut app.window, queue));
    let ok = at(&mut app, "OK");
    app.counted(close_search_alert(), |app| click(&mut app.window, ok));
    assert!(draws(&mut app, "search-track-track-40-1-1"), "the card stays under the alert");
    app.finish();
}

#[gpui::test]
async fn a_failed_search_says_why_once_and_shows_no_card(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    focus_field(&mut app);
    app.counted(search_typed(QUERY.len()), |app| {
        app.window.type_text(QUERY);
        pause_typing(app);
        app.host.opened_library().search().fail(BridgeError::internal("The index is unreadable"));
    });
    let alerts = |app: &mut FakeApp| {
        redraw(app);
        let painted = app.window.painted_elements().into_iter();
        painted.filter(|(_, said, _)| said.starts_with("Search failed:")).count()
    };
    assert_eq!(alerts(&mut app), 1);
    assert!(!paints(&mut app, "No matches") && !draws(&mut app, ROW));
    let ok = at(&mut app, "OK");
    app.counted(close_search_alert(), |app| click(&mut app.window, ok));
    assert_eq!(alerts(&mut app), 0, "the alert does not come back");
    app.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_the_card_after_the_window(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    search(&mut app, QUERY, Found { tracks: vec![track(40, 1)], ..Found::default() }.results());
    app.window.activate_accessibility();
    app.settle().unwrap();
    let read = app.window.read_aria();
    let named = |role: &str, label: &str| {
        let found = read.iter().position(|node| node["role"] == role && node["label"] == label);
        found.unwrap_or_else(|| panic!("no {role} {label}: {read:#?}"))
    };
    let track = named("Button", "Album 40 Track 1-01, Mara Quill, Album 40, 3:00");
    let tab = named("Tab", "Library");
    let heading = named("Heading", "Tracks");
    assert!(tab < heading && heading < track, "{tab} {heading} {track}");
    app.finish();
}

/// Searches for an album on a computer whose language is `language`, and reads where the card's
/// row and the person's menu button, after the search field, are painted.
async fn card_and_menu(language: &'static str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let mut app = open_in(language, |_| {}).await;
    search(&mut app, QUERY, album_found().results());
    let mut bounds = |id| app.window.visual.debug_bounds(id).expect("the window draws it");
    let painted = (bounds(ROW), bounds("avatar-button"));
    app.finish();
    painted
}

mod the_search_card_opens_under_its_field {
    use super::*;

    #[gpui::test]
    async fn in_english(_cx: &mut TestAppContext) {
        let (row, menu) = card_and_menu("en-US").await;
        // The card ends where the field does, a gap before the menu button.
        assert_eq!(row.right() + ThemeSpace::RELATED, menu.left() - ThemeSpace::GROUP);
    }

    #[gpui::test]
    async fn in_hebrew(_cx: &mut TestAppContext) {
        let (row, menu) = card_and_menu("he").await;
        assert_eq!(row.left() - ThemeSpace::RELATED, menu.right() + ThemeSpace::GROUP);
    }
}
