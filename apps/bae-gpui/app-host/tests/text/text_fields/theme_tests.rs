//! An open field paints as one opened in the window's current theme.

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, size, AppContext, Background, BorrowAppContext, Context, Entity, Focusable,
    IntoElement, ParentElement, Render, Styled, Window,
};

use crate::{
    component_window::dark_theme,
    painted_scene::{Painted, Painter},
};

/// One field in a window. The view does not observe the theme, so the window redraws only when
/// the field hears the change itself.
struct OneField(Entity<TextEditor>);

impl Render for OneField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_4().w(px(332.)).child(self.0.clone())
    }
}

/// What a focused boxed field paints in a window that opened in `from` and then took `to`. The
/// field shows its caret, or with `selected` its whole text selected.
fn painted(from: GpuiAppearance, to: GpuiAppearance, selected: bool) -> Painted {
    let settings = crate::settings_directory();
    let mut preferences = GpuiAppearancePreferences::open(settings.path());
    preferences.change(|appearance| *appearance = from).unwrap();
    let mut painter = Painter::new();
    painter.cx.update(|cx| cx.set_global(preferences));
    painter.paint_after(
        size(px(400.), px(300.)),
        |window, cx| {
            let theme = GpuiWindowTheme::observe(window, cx);
            let strings = cx.new(|_| crate::test_strings::english());
            let options = EditorOptions {
                id: "name".into(),
                label: "Name".into(),
                placeholder: "Enter a name".into(),
                input: InputKind::Text,
            };
            let editor =
                BoxedField::editor(options, "Home music".into(), strings, theme, window, cx);
            editor.update(cx, |editor, _| editor.freeze_caret());
            editor.focus_handle(cx).focus(window, cx);
            if selected {
                editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
            }
            cx.new(|_| OneField(editor))
        },
        |cx| {
            cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
                preferences.change(|appearance| *appearance = to).unwrap();
            });
        },
    )
}

/// Checks that a field that opened in the light theme and then took the dark one paints as a
/// field that opened in the dark one, with its caret, or with `selected` its text selected.
fn assert_an_open_field_follows_the_theme(selected: bool) {
    let light = GpuiAppearance { mode: GpuiAppearanceMode::Light, ..GpuiAppearance::default() };
    let dark_orchid = GpuiAppearance {
        mode: GpuiAppearanceMode::Dark,
        accent: AccentChoice::Orchid,
        ..GpuiAppearance::default()
    };
    let selection = Background::from(dark_theme(AccentChoice::Orchid).text_selection());
    let fresh = painted(dark_orchid, dark_orchid, selected);
    assert_eq!(fresh.quads.iter().any(|quad| quad.background == selection), selected);
    assert_ne!(painted(light, light, selected), fresh, "the two themes paint the field alike");
    assert_eq!(painted(light, dark_orchid, selected), fresh);
}

mod a_field_being_edited_takes_a_new_accent {
    use super::*;

    #[test]
    fn caret() {
        assert_an_open_field_follows_the_theme(false);
    }

    #[test]
    fn selected_text() {
        assert_an_open_field_follows_the_theme(true);
    }
}
