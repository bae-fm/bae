use std::rc::Rc;

use bae_gpui_bae_kit::bridge_words::StatusTone;
use bae_gpui_bae_kit_views::{
    control::Control, AnchorBounds, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
    GpuiRow, RowPress, RowPressKind, RowText, RowValue,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_settings_window::GpuiInfoTip;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

const NOTE: &str = "This library is on this computer alone.";
const LONG_VALUE: &str = "Synced with the Mac in the study, the laptop in the kitchen, the phone \
                          in the hall, the tablet in the bedroom, the television in the living \
                          room and the computer at the office a moment ago";

pub(super) const SCENES: [Scene<ComponentDraw>; 19] = [
    component("gpui.component.row.label", |w, cx| draw(|_| (), w, cx)),
    component("gpui.component.row.value", |w, cx| draw(|row| value(row, None), w, cx)),
    component("gpui.component.row.long-value", |w, cx| {
        draw(
            |row| {
                let value = RowText { text: LONG_VALUE.into(), tone: None };
                row.value = Some(RowValue::Wrapping(value));
            },
            w,
            cx,
        )
    }),
    component("gpui.component.row.tone", |w, cx| {
        draw(|row| value(row, Some(StatusTone::Success)), w, cx)
    }),
    component("gpui.component.row.note", |w, cx| draw(|row| row.note = Some(NOTE.into()), w, cx)),
    component("gpui.component.row.opens-something", |w, cx| {
        draw_pressed(RowPressKind::OpensPage, w, cx)
    }),
    component("gpui.component.row.open-folder", |w, cx| {
        draw_pressed(RowPressKind::OpensFolder, w, cx)
    }),
    component("gpui.component.row.controls", |w, cx| {
        let button = button("Set up", true, cx);
        draw(|row| row.controls.push(button), w, cx)
    }),
    component("gpui.component.row.strong", |w, cx| draw(|row| row.strong = true, w, cx)),
    component("gpui.component.row.tag", |w, cx| {
        draw(|row| row.chip = Some("Member".into()), w, cx)
    }),
    component("gpui.component.row.destructive-action", |w, cx| {
        draw_pressed(RowPressKind::Removes, w, cx)
    }),
    component("gpui.component.row.selected", |w, cx| draw(|row| row.selected = true, w, cx)),
    component("gpui.component.row.button", |w, cx| {
        draw_pressed(RowPressKind::Label { shows_chevron: false }, w, cx)
    }),
    component("gpui.component.row.info", draw_info),
    component("gpui.component.row.note-tone-danger", |w, cx| {
        draw(
            |row| {
                row.note = Some(RowText { text: NOTE.into(), tone: Some(StatusTone::Danger) });
            },
            w,
            cx,
        )
    }),
    component("gpui.component.row.tone-danger", |w, cx| {
        draw(|row| value(row, Some(StatusTone::Danger)), w, cx)
    }),
    component("gpui.component.row.tone-warning", |w, cx| {
        draw(|row| value(row, Some(StatusTone::Warning)), w, cx)
    }),
    component("gpui.component.row.nested", |w, cx| draw_nested(true, w, cx)),
    component("gpui.component.row.nested-off", |w, cx| draw_nested(false, w, cx)),
];

fn draw_info(window: &mut Window, cx: &mut App) -> AnyElement {
    let tip = GpuiInfoTip {
        control: Control::new("about-sync", "About Sync", &cx.focus_handle()),
        anchor: AnchorBounds::default(),
        theme: BaeShotLook::COMPONENT.theme(),
    };
    let tip = tip.element(|_, _, _| (), cx);
    draw(|row| row.info = Some(tip), window, cx)
}

fn value(row: &mut GpuiRow, tone: Option<StatusTone>) {
    row.value = Some(RowValue::Line(RowText { text: "Synced".into(), tone }));
}

fn button(label: &'static str, enabled: bool, cx: &App) -> AnyElement {
    GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
        Control::new("set-up", label, &cx.focus_handle()).enabled(enabled),
        BaeShotLook::COMPONENT.theme(),
        ButtonAction::Press,
        |_, _| (),
        cx,
    )
}

fn draw_pressed(kind: RowPressKind, window: &mut Window, cx: &mut App) -> AnyElement {
    let press = RowPress {
        kind,
        id: "press-row".into(),
        focus: cx.focus_handle(),
        perform: Rc::new(|_, _| ()),
    };
    draw(|row| row.press = Some(press), window, cx)
}

fn draw(change: impl FnOnce(&mut GpuiRow), window: &mut Window, cx: &mut App) -> AnyElement {
    let mut row = GpuiRow::new("Sync");
    change(&mut row);
    boxed(vec![BoxRow::Row(Box::new(row))], window, cx)
}

fn draw_nested(enabled: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let library = GpuiRow::new("Library");
    let mut sync = GpuiRow::new("Sync");
    sync.nested = true;
    sync.enabled = enabled;
    sync.controls.push(button("Set up", enabled, cx));
    boxed(vec![BoxRow::Row(Box::new(library)), BoxRow::Row(Box::new(sync))], window, cx)
}

fn boxed(rows: Vec<BoxRow>, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(
        GpuiBox { rows, empty: None }
            .element(look.theme(), &look.strings(), window, cx)
            .into_any_element(),
    )
}
