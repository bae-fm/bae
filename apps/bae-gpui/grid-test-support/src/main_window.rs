//! The main window's sizes and layout, and what a person does on the app's main window.

mod album_page_release_tests;
mod album_page_track_menu_tests;
mod app_stage;
mod document_focus_tests;
mod drop_tests;
mod go_to_now_playing_tests;
mod library_list_change_tests;
mod library_search;
mod library_section_switch_tests;
mod library_side_pane_spring_tests;
mod library_side_pane_tests;
mod library_switch_tests;
mod library_window_resize_tests;
mod main_menu_tests;
mod main_window_accessibility_tests;
mod main_window_chrome_tests;
mod main_window_size_tests;
mod playback_bar_tests;
mod playback_message_tests;
mod playing_fixture_tests;
mod preview_focus_tests;
mod release_editor_leaving_tests;
mod release_editor_play_tests;
mod release_editor_tests;
mod sheet_cancel_interaction_tests;
mod side_pane_direction_tests;
mod title_bar_interaction_tests;

use bae_gpui_bae_kit::BridgeAlbumGridFrame;
use gpui::{Bounds, Pixels};

use crate::grid_fixture::{Albums, GridFixture};

/// The grid of 40 albums in the main window of `size`, with its motions running at `hz`.
async fn main_window(size: (f32, f32), hz: u32) -> GridFixture {
    let mut fixture = still_main_window(Albums::flat(40), size).await;
    fixture.show_at(hz);
    fixture.allow_motion();
    fixture
}

/// The grid of `albums` in the main window of `size`, with motion off.
async fn still_main_window(albums: Albums, size: (f32, f32)) -> GridFixture {
    let mut fixture = GridFixture::open(albums).await;
    fixture.stand_in_main_window();
    fixture.resize(size.0, size.1);
    fixture
}

/// Open or close the side pane, and stop at its first draw.
fn toggle(fixture: &mut GridFixture, open: bool) {
    fixture.show_parts(|parts| parts.side_pane_open = open);
    fixture.answer_before_any_frame();
}

/// Where `id` stands, which a window draws.
fn bounds(fixture: &mut GridFixture, id: &'static str) -> Bounds<Pixels> {
    fixture.bounds(id).unwrap_or_else(|| panic!("the window draws no {id}"))
}

/// Each card that paints in `start` stands in `back` where it stood.
#[track_caller]
fn assert_came_back(start: &BridgeAlbumGridFrame, back: &BridgeAlbumGridFrame) {
    for (name, card) in start.cards.iter().filter(|(_, card)| card.opacity > 0.) {
        let now = back.cards.get(name).unwrap_or_else(|| panic!("{name} is not drawn"));
        let off = now.rect.distance(card.rect);
        assert!(off <= 1., "{name} came back {off} points from its place");
    }
}

/// The left edge of the cards of the first column in `frame`.
fn first_column(frame: &BridgeAlbumGridFrame) -> f64 {
    frame.cards.values().map(|card| card.rect.left).fold(f64::MAX, f64::min)
}
