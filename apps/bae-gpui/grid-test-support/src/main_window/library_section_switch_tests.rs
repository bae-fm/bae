//! The person leaves the library for another section with an album's detail open and comes
//! back: the library comes back on its first frame as it left, the detail open and nothing
//! moving.

use std::collections::HashMap;

use bae_gpui_bae_kit::{BridgeAlbumGridFrame, BridgeFrameItem};
use gpui::TestAppContext;

use super::{main_window, toggle};
use crate::{
    grid_app_tests::library_frame_time_tests::{motion, Display, ONE_HUNDRED_TWENTY, SIXTY},
    grid_motion_frame::{in_both_windows, WIDE},
};

async fn comes_back(size: (f32, f32)) {
    let mut fixture = main_window(size, 60).await;
    let card = fixture.rows()[0][0];
    fixture.click_to_first_draw(card);
    fixture.motion();
    let open = fixture.shown();
    assert!(open.detail.is_some_and(|detail| detail.height > 40.), "the detail opened");
    fixture.show_parts(|parts| parts.other_section_shown = true);
    fixture.each_motion_frame(|_| {});
    assert!(fixture.bounds(card).is_none(), "the other section shows alone");
    fixture.show_parts(|parts| parts.other_section_shown = false);
    let back = fixture.shown();
    assert_eq!((back.view.offset, back.detail), (open.view.offset, open.detail));
    for frame in fixture.motion() {
        assert_eq!((frame.view.items, frame.detail), (back.view.items.clone(), back.detail));
    }
    fixture.finish();
}

mod library_comes_back_with_its_detail_open_and_nothing_moving {
    use super::*;

    in_both_windows! {
        from_another_section: comes_back();
    }
}

/// The cards `frame` paints. The first frame back also builds cards below the view.
fn painted(frame: BridgeAlbumGridFrame) -> HashMap<String, BridgeFrameItem> {
    frame.view.items.into_iter().filter(|(_, card)| card.opacity > 0.).collect()
}

/// The pane opened on another section is beside the library when it comes back, which lays
/// out beside it with no motion of the pane's.
#[gpui::test]
async fn the_library_comes_back_beside_the_pane(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.show_parts(|parts| parts.other_section_shown = true);
    fixture.each_motion_frame(|_| {});
    toggle(&mut fixture, true);
    fixture.each_motion_frame(|_| {});
    fixture.show_parts(|parts| parts.other_section_shown = false);
    let back = painted(fixture.shown());
    for frame in fixture.motion() {
        assert_eq!(painted(frame), back);
    }
    fixture.finish();
}

/// The section that leaves fades out over 200 ms, each frame drawn once, within `limit` draws.
async fn changes_section_within(display: Display, limit: usize) {
    let mut fixture = main_window(WIDE, display.hz).await;
    for other in [true, false] {
        let interaction = "Change the main window's section";
        let frames = motion(&mut fixture, display, limit, interaction, |fixture| {
            fixture.show_parts(|parts| parts.other_section_shown = other);
        });
        // The fade's 200 ms, but for the frame that ends it.
        assert!(frames >= display.hz as usize / 5 - 1, "the fade draws {frames} frames");
    }
    fixture.finish();
}

#[gpui::test]
async fn a_change_of_section_draws_within_its_limits(_cx: &mut TestAppContext) {
    changes_section_within(SIXTY, 14).await;
}

#[gpui::test]
async fn a_change_of_section_draws_within_its_limits_at_120_hz(_cx: &mut TestAppContext) {
    changes_section_within(ONE_HUNDRED_TWENTY, 26).await;
}
