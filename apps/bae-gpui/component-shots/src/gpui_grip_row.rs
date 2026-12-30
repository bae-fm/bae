use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_settings_window::GpuiGripRow;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

/// One shot for each row of `GpuiGripRow`'s preview.
pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.grip-row.in-a-list", |w, cx| rows(true, w, cx)),
    component("gpui.component.grip-row.switch-held", |w, cx| rows(false, w, cx)),
];

/// Two rows of the MusicBrainz list, the first's switch held where `can_change` is false.
fn rows(can_change: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let rows = vec![
        row("bae mirror", "Updated twice a week.", true, can_change, 0, cx),
        row("musicbrainz.org", "Has the newest releases, but can be slow.", false, true, 1, cx),
    ];
    preview(
        GpuiBox { rows, empty: None }
            .element(BaeShotLook::theme(), &BaeShotLook::strings(), window, cx)
            .into_any_element(),
    )
}

fn row(
    title: &'static str,
    note: &'static str,
    on: bool,
    can_change: bool,
    index: usize,
    cx: &mut App,
) -> BoxRow {
    let (grip, switch) = (format!("grip-{index}"), format!("source-{index}"));
    let row = GpuiGripRow {
        title: title.into(),
        note: note.into(),
        grip: Control::new(
            gpui::SharedString::from(grip),
            format!("Move {title}, MusicBrainz"),
            &cx.focus_handle(),
        ),
        switch: Control::new(
            gpui::SharedString::from(switch),
            format!("{title}, MusicBrainz"),
            &cx.focus_handle(),
        )
        .enabled(can_change),
        on,
    }
    .row((), |_, _, _| (), |_, _, _| (), BaeShotLook::theme(), cx);
    BoxRow::Row(Box::new(row))
}
