//! A screen reader reads the window's parts, and the keyboard moves through them, in the
//! order title bar, section, side pane, playback bar.

use gpui::TestAppContext;

use super::{still_main_window, toggle};
use crate::{grid_fixture::Albums, grid_motion_frame::WIDE};

const PARTS: [&str; 4] = ["title-bar", "other-section", "side-pane", "playback-bar"];

#[gpui::test]
async fn a_screen_reader_reads_the_parts_in_order(_cx: &mut TestAppContext) {
    let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
    fixture.show_parts(|parts| parts.other_section_shown = true);
    assert_eq!(fixture.read_order(&PARTS), ["title-bar", "other-section", "playback-bar"]);
    toggle(&mut fixture, true);
    assert_eq!(fixture.read_order(&PARTS), PARTS);
    toggle(&mut fixture, false);
    assert_eq!(fixture.read_order(&PARTS), ["title-bar", "other-section", "playback-bar"]);
    fixture.finish();
}

#[gpui::test]
async fn the_keyboard_moves_through_the_parts_in_order(_cx: &mut TestAppContext) {
    let mut fixture = still_main_window(Albums::flat(40), WIDE).await;
    fixture.show_parts(|parts| parts.other_section_shown = true);
    toggle(&mut fixture, true);
    for part in PARTS {
        assert_eq!(fixture.focus_next(&PARTS), part);
    }
    fixture.finish();
}
