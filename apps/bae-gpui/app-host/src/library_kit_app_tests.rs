mod mac_track_row_reading_order_tests;
mod redundant_icons_hidden_tests;
mod track_lead_box_tests;

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiTrackRow, TrackLeadActions};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{BridgeCurrentTrackState, BridgeDurationClock, BridgeTrackRating};
use bae_gpui_bae_kit_store::Track;
use gpui::{px, AnyElement, App, Window};
use serde_json::Value;

use crate::{
    notices_rows_steps::{theme, Asked},
    test_strings::english,
};

/// A track of an album's list with no artist of its own.
fn track(title: &str, position: &str, current: Option<BridgeCurrentTrackState>) -> Track {
    Track {
        id: format!("track-{position}"),
        title: title.into(),
        duration_clock: BridgeDurationClock::of_length(303_000),
        display_artist: None,
        position_text: position.into(),
        rating: BridgeTrackRating::Hidden,
        current,
    }
}

/// The album page's row of `track`, whose presses `asked` records.
fn album_row(
    id: &'static str,
    track: &Track,
    hover: bool,
    asked: &Asked,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle()).read(cx).clone();
    let actions = TrackLeadActions {
        focus,
        on_play: Rc::new(asked.press("play")),
        on_pause: Rc::new(asked.press("pause")),
        on_resume: Rc::new(asked.press("resume")),
    };
    let strings = english();
    let mut row = GpuiTrackRow::album(id, track, px(22.), actions, &strings);
    row.hover = hover;
    row.element(
        theme(),
        &strings,
        |_, _, _, _| unreachable!("an album row shows no cover"),
        |_, _, _| unreachable!("an album row names no one"),
        window,
        cx,
    )
}

/// The `aria` of each node a screen reader reads, in order.
fn read_in_order(window: &mut HarnessWindow) -> Vec<Value> {
    window.read_in_order().into_iter().map(|mut node| node["aria"].take()).collect()
}
