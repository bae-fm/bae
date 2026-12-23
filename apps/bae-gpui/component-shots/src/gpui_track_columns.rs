use std::rc::Rc;

use bae_gpui_album_page::{GpuiTrackColumns, TrackColumnsGroup};
use bae_gpui_album_tracks::{GpuiTrackLead, GpuiTrackRow, TrackLeadActions};
use bae_gpui_bae_kit::{BridgeDurationClock, BridgeTrackRating};
use bae_gpui_bae_kit_store::Track;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

const TITLES: [&str; 9] = [
    "Harbor Lights",
    "The Long Way Home",
    "Second Floor",
    "Low Tide Hours",
    "Tin Roof",
    "Margins",
    "Weather Report Card",
    "Old Dog",
    "Night Ferry",
];
const LENGTH_MS: u64 = 272_000;

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.track-columns.default", |w, cx| columns(None, two_tracks(), w, cx)),
    component("gpui.component.track-columns.side-heading", |w, cx| {
        columns(Some("Side A"), two_tracks(), w, cx)
    }),
    component("gpui.component.track-columns.nine-tracks", |w, cx| {
        columns(None, vec![run(0..5), run(5..9)], w, cx)
    }),
    component("gpui.component.track-columns.eight-tracks", |w, cx| {
        columns(None, vec![run(0..8)], w, cx)
    }),
];

/// The position, title and length of each row of a column.
type Column = Vec<(usize, &'static str, u64)>;

fn two_tracks() -> Vec<Column> {
    vec![vec![(1, TITLES[0], LENGTH_MS)], vec![(6, TITLES[3], 303_000)]]
}

fn run(tracks: std::ops::Range<usize>) -> Column {
    tracks.map(|index| (index + 1, TITLES[index], LENGTH_MS)).collect()
}

fn columns(
    heading: Option<&'static str>,
    columns: Vec<Column>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let (theme, strings) = (look.theme(), look.strings());
    let columns = columns
        .into_iter()
        .map(|column| {
            let rows: Vec<_> = column
                .into_iter()
                .map(|(position, title, length)| row(position, title, length, window, cx))
                .collect();
            div().flex().flex_col().children(rows).into_any_element()
        })
        .collect();
    let group = TrackColumnsGroup { heading: heading.map(Into::into), columns, total: None };
    let drawn = GpuiTrackColumns { groups: vec![group] }.element(theme, &strings, cx);
    preview(div().w(px(580.)).child(drawn))
}

fn row(
    position: usize,
    title: &str,
    length_ms: u64,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    let track = Track {
        id: format!("track-{position}"),
        title: title.into(),
        duration_clock: BridgeDurationClock::of_length(length_ms),
        display_artist: None,
        position_text: position.to_string(),
        rating: BridgeTrackRating::Stars { mine: None },
        current: None,
    };
    let actions = TrackLeadActions {
        focus: cx.focus_handle(),
        on_play: Rc::new(|_, _| ()),
        on_pause: Rc::new(|_, _| ()),
        on_resume: Rc::new(|_, _| ()),
    };
    let width = GpuiTrackLead::widest_number([track.position_text.as_str()], window);
    let id = gpui::ElementId::Name(format!("row-{position}").into());
    let row = GpuiTrackRow::album(id, &track, width, actions, &strings);
    let row = row.album_element(look.theme(), &strings, window, cx);
    div().w_full().h(px(40.)).child(row).into_any_element()
}
