use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_release_editing::{GpuiInlineField, InlineFieldOptions};
use bae_gpui_services::serial_commands::SerialCommands;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Task, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

const SHORT: &str = "Harbor Records";
const LONG: &str = "Harbor Records and the Northern Sound Company";

/// One row of the board.
#[derive(Clone, Copy, Default)]
struct Row {
    value: &'static str,
    large: bool,
    quiet: bool,
    fits_value: bool,
    off: bool,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.inline-field.value", |w, cx| {
        draw(Row { value: SHORT, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.empty", |w, cx| draw(Row::default(), w, cx)),
    component("gpui.component.inline-field.long-value", |w, cx| {
        draw(Row { value: LONG, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.large", |w, cx| {
        draw(Row { value: SHORT, large: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.large-empty", |w, cx| {
        draw(Row { large: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.quiet", |w, cx| {
        draw(Row { value: SHORT, quiet: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.quiet-empty", |w, cx| {
        draw(Row { quiet: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.fits-its-value", |w, cx| {
        draw(Row { value: SHORT, fits_value: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.fits-long-value", |w, cx| {
        draw(Row { value: LONG, fits_value: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.fits-empty", |w, cx| {
        draw(Row { fits_value: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.inline-field.off", |w, cx| {
        draw(Row { value: SHORT, off: true, ..Row::default() }, w, cx)
    }),
];

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let field = window.use_keyed_state("inline-field", cx, |window, cx| {
        let editor = EditorOptions {
            id: "label".into(),
            label: "Label".into(),
            placeholder: "\u{2014}".into(),
            input: InputKind::Text,
        };
        let options = InlineFieldOptions {
            editor,
            large: row.large,
            quiet: row.quiet,
            fits_value: row.fits_value,
            empty_mark: false,
        };
        let writes = SerialCommands::default();
        let theme = GpuiWindowTheme::fixed(BaeShotLook::COMPONENT.theme(), cx);
        let field = GpuiInlineField::new(
            options,
            row.value.into(),
            cx.new(|_| BaeShotLook::COMPONENT.strings()),
            theme,
            &EditingCommitCommands::new(cx),
            move |_, window, cx| writes.push(|_, _| Task::ready(Ok(())), window, cx),
            window,
            cx,
        );
        if row.off {
            field.set_enabled(false, window, cx);
        }
        field
    });
    preview(div().w(px(260.)).flex().flex_col().child(field)).into_any_element()
}
