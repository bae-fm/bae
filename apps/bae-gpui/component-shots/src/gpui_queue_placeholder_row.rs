use bae_gpui_playback_panes::GpuiQueuePlaceholderRow;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, IntoElement, ParentElement, Styled};

use crate::{
    gpui_track_row::{at_rest, listed_row, no_saves},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.queue-placeholder-row.not-loaded", |_, _| {
        preview(div().w_full().child(placeholder()))
    }),
    component("gpui.component.queue-placeholder-row.beside-a-loaded-row", |window, cx| {
        let saves = no_saves(cx);
        let loaded = listed_row("Margins", 295_000, at_rest(), &saves, |_| (), window, cx);
        preview(div().w_full().flex().flex_col().child(loaded).child(placeholder()))
    }),
];

fn placeholder() -> AnyElement {
    GpuiQueuePlaceholderRow { theme: BaeShotLook::theme() }.element().into_any_element()
}
