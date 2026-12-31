//! The words in place of Play and the entries behind the header's ⋯.

use std::time::Duration;

use bae_gpui_bae_kit::{BridgeAlbumRating, BridgeHearter};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, TestAppContext};

use super::stage::{Album, Details, Stage};

async fn open(album: Album) -> Stage {
    Stage::open(album, "release-1", Details::default()).await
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
    assert!(painted.contains(&"Only on Ana’s Mac".to_owned()), "{painted:?}");
    stage.finish();
}

#[gpui::test]
async fn the_album_menu_lists_its_entries_in_order(_cx: &mut TestAppContext) {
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
