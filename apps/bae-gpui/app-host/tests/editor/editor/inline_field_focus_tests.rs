//! An inline field's words stay where they are when the person clicks into the field and leaves
//! it again.

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiWindowTheme};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use bae_gpui_release_editing::{GpuiInlineField, InlineFieldOptions};
use bae_gpui_services::serial_commands::SerialCommands;
use gpui::{
    div, px, App, AppContext, Bounds, Context, Entity, EntityInputHandler, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Styled, Task, TestAppContext,
    Window,
};

use crate::component_window::{dark_theme, ComponentWindow};

/// One inline field that fits its value, in a column 260 wide.
pub(super) struct FittedField {
    field: Entity<GpuiInlineField>,
    root: FocusHandle,
}

impl FittedField {
    pub(super) async fn open(value: &'static str) -> ComponentWindow<Self> {
        ComponentWindow::open(move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let field = inline_field(value, true, false, window, cx);
            let editor = field.read(cx).field().read(cx).editor().clone();
            editor.update(cx, |editor, _| editor.freeze_caret());
            Self { field, root }
        })
        .await
    }
}

/// An inline field with `value`, whose writes succeed.
pub(super) fn inline_field(
    value: &'static str,
    fits_value: bool,
    large: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiInlineField> {
    cx.new(|cx| {
        let editor = EditorOptions {
            id: "label".into(),
            label: "Label".into(),
            placeholder: "\u{2014}".into(),
            input: InputKind::Text,
        };
        let options =
            InlineFieldOptions { editor, large, quiet: false, fits_value, empty_mark: false };
        let writes = SerialCommands::default();
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
        GpuiInlineField::new(
            options,
            value.into(),
            cx.new(|_| crate::test_strings::english()),
            theme,
            &EditingCommitCommands::new(cx),
            move |_, window, cx| writes.push(|_, _| Task::ready(Ok(())), window, cx),
            window,
            cx,
        )
    })
}

impl Render for FittedField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let window_root = div()
            .size_full()
            .px(px(20.))
            .pt(px(15.))
            .track_focus(&self.root)
            .child(div().w(px(260.)).flex().flex_col().child(self.field.clone()));
        ViewWorkCounter::root(window_root, cx)
    }
}

fn fitted_editor(fixture: &mut ComponentWindow<FittedField>) -> Entity<TextEditor> {
    let view = fixture.window;
    fixture
        .app
        .cx
        .read(|cx| view.read(cx).unwrap().field.read(cx).field().read(cx).editor().clone())
}

/// Where the field paints the first letter of its value.
fn first_glyph(fixture: &mut ComponentWindow<FittedField>) -> Bounds<Pixels> {
    let editor = fitted_editor(fixture);
    fixture.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor
                .bounds_for_range(0..1, Bounds::default(), window, cx)
                .expect("the field has painted its value")
        })
    })
}

#[gpui::test]
async fn the_first_glyph_does_not_move(_cx: &mut TestAppContext) {
    let mut fixture = FittedField::open("Harbor Records").await;
    let at_rest = first_glyph(&mut fixture);
    assert_eq!(at_rest.origin.x, px(20.), "the words keep the column's edge");

    fixture.input("Focus the field", |window| window.click("label"));
    fixture.input("Put the caret after the value", |window| window.shortcut("end"));
    let editor = fitted_editor(&mut fixture);
    let focused =
        fixture.input.visual.update(|window, cx| editor.focus_handle(cx).is_focused(window));
    assert!(focused, "the field has the keyboard");
    assert_eq!(first_glyph(&mut fixture), at_rest);

    fixture.update("Leave the field", |view, window, cx| view.root.focus(window, cx));
    assert_eq!(first_glyph(&mut fixture), at_rest);
    fixture.finish();
}
