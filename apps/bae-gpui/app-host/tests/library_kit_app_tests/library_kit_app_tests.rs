mod mac_track_row_reading_order_tests;
mod mac_track_row_save_tests;
mod redundant_icons_hidden_tests;
mod track_lead_box_tests;

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiTrackRow, TrackLeadActions, TrackSaves};
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCurrentTrackState, BridgeDurationClock, BridgeTrackRating,
};
use bae_gpui_bae_kit_store::{LatestStream, Track};
use bae_gpui_bae_kit_views::focus;
use gpui::{px, AnyElement, App, Window};

use crate::{
    stage::{theme, Asked},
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

/// The saves of a row whose track is not being saved.
fn no_saves(cx: &mut App) -> TrackSaves {
    TrackSaves { shares: LatestStream::default(), theme: GpuiWindowTheme::fixed(theme(), cx) }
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
    let focus = focus::kept_focus(id, window, cx);
    let actions = TrackLeadActions {
        focus,
        on_play: Rc::new(asked.press("play")),
        on_pause: Rc::new(asked.press("pause")),
        on_resume: Rc::new(asked.press("resume")),
    };
    let strings = english();
    let saves = no_saves(cx);
    let mut row = GpuiTrackRow::album(id, track, px(22.), actions, &saves, &strings);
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
