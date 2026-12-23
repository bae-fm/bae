//! The header's presses and the entries behind its ⋯.

use std::time::Duration;

use bae_gpui_bae_kit::{BridgeAlbumRating, BridgeHearter};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, TestAppContext};

use super::stage::{Album, Details, Stage};

async fn open(album: Album) -> Stage {
    Stage::open(album, "release-1", Details::default()).await
}

#[gpui::test]
async fn play_asks_to_play(_cx: &mut TestAppContext) {
    let mut stage = open(Album::default()).await;
    stage.window.input("Play", |window| window.click("album-header-play"));
    assert_eq!(stage.asked(), ["play"]);
    stage.finish();
}

#[gpui::test]
async fn a_release_segment_picks_its_release(_cx: &mut TestAppContext) {
    let mut stage = open(Album::default()).await;
    stage.window.input("Pick a release", |window| window.click("release-2"));
    assert_eq!(stage.asked(), ["select release-2"]);
    stage.finish();
}

fn hearted_by_another() -> BridgeAlbumRating {
    BridgeAlbumRating::Heart {
        hearted: false,
        hearters: Some(vec![BridgeHearter::Member { name: "Ana".into() }]),
    }
}

/// The lines of the open ⋯ menu.
fn menu_lines(stage: &mut Stage) -> Vec<String> {
    stage.window.input("Open the options", |window| window.click("album-header-options"));
    stage.painted()
}

/// Choose the line `line` of the ⋯ menu of an album whose release can become
/// the primary one, under the Heart system.
async fn choose(line: &'static str, asked: &str) {
    let mut stage = open(Album { rating: hearted_by_another, ..Album::default() }).await;
    stage.window.input("Open the options", |window| window.click("album-header-options"));
    stage.window.input("Choose a menu line", |window| window.click(line));
    assert_eq!(stage.asked(), [asked]);
    stage.finish();
}

macro_rules! menu_lines_run_their_handlers {
    ($($test:ident: $line:literal => $asked:literal),+ $(,)?) => {
        $(
            #[gpui::test]
            async fn $test(_cx: &mut TestAppContext) {
                choose($line, $asked).await;
            }
        )+
    };
}

menu_lines_run_their_handlers!(
    shuffle_runs: "menu-line-0" => "shuffle",
    play_next_runs: "menu-line-1" => "play next",
    add_to_queue_runs: "menu-line-2" => "add to queue",
    add_heart_runs: "menu-line-5" => "heart true",
    edit_runs: "menu-line-7" => "edit",
    manage_storage_runs: "menu-line-8" => "manage storage",
    export_runs: "menu-line-9" => "export",
    save_as_runs: "menu-line-10" => "save as",
    set_as_primary_runs: "menu-line-12" => "set as primary",
    delete_release_runs: "menu-line-14" => "delete release",
    delete_album_runs: "menu-line-15" => "delete album",
);

#[gpui::test]
async fn a_rating_chosen_from_the_rate_submenu_rates_the_album(_cx: &mut TestAppContext) {
    let rating = || BridgeAlbumRating::Stars { mine: None, raters: None };
    let mut stage = open(Album { rating, ..Album::default() }).await;
    stage.window.input("Open the options", |window| window.click("album-header-options"));
    // Shuffle, Play next, Add to queue, then Rate, which opens to five stars.
    for key in ["down", "down", "down", "down", "right"] {
        stage.window.input("Move through the menu", |window| window.shortcut(key));
    }
    stage.window.input("Choose five stars", |window| window.shortcut("enter"));
    assert_eq!(stage.asked(), ["rate Some(Five)"]);
    stage.finish();
}

#[gpui::test]
async fn resting_on_the_words_in_place_of_play_names_the_device(_cx: &mut TestAppContext) {
    let mut stage = open(Album { unplayable: true, ..Album::default() }).await;
    assert!(!stage.shows("album-header-play"));
    let (_, words) = stage
        .window
        .input
        .painted_texts()
        .into_iter()
        .find(|(text, _)| text == "Not on this device")
        .expect("the header says why in place of Play");
    stage.window.counted(WorkBudget::discrete("Rest on the words"), |window| {
        window.visual.simulate_mouse_move(words.center(), None, Modifiers::none());
        window.visual.executor().advance_clock(Duration::from_secs(1));
    });
    let painted = stage.painted();
    assert!(painted.contains(&"On Ana’s Mac".to_owned()), "{painted:?}");
    stage.finish();
}

#[gpui::test]
async fn the_menu_lists_the_album_entries_in_the_mac_order(_cx: &mut TestAppContext) {
    let mut stage = open(Album { rating: hearted_by_another, ..Album::default() }).await;
    let lines = menu_lines(&mut stage);
    let order = [
        "Shuffle",
        "Play next",
        "Add to queue",
        "Ana hearted it",
        "Add heart",
        "Edit…",
        "Manage storage…",
        "Export…",
        "Save as…",
        "Set as primary release",
        "Delete release",
        "Delete album…",
    ];
    let at: Vec<_> = order
        .iter()
        .map(|entry| {
            lines.iter().position(|line| line == entry).unwrap_or_else(|| {
                panic!("the menu has no {entry}: {lines:?}");
            })
        })
        .collect();
    assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{lines:?}");
    stage.finish();
}

#[gpui::test]
async fn a_chosen_heart_replaces_the_one_the_read_holds(_cx: &mut TestAppContext) {
    let album = Album { rating: hearted_by_another, chosen_heart: Some(true), ..Album::default() };
    let mut stage = open(album).await;
    let lines = menu_lines(&mut stage);
    assert!(lines.contains(&"Remove heart".to_owned()), "{lines:?}");
    stage.finish();
}
