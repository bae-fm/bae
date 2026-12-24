//! An open field paints as one opened in the window's current theme.

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, size, AppContext, BorrowAppContext, Context, Entity, Focusable, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::painted_scene::{Painted, Painter};

/// One field in a window. The view does not observe the theme, so the window redraws only when
/// the field hears the change itself.
struct OneField(Entity<TextEditor>);

impl Render for OneField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_4().w(px(332.)).child(self.0.clone())
    }
}

/// What a focused boxed field, which shows its caret, paints in a window that opened in `from`
/// and then took `to`.
fn painted(from: GpuiAppearance, to: GpuiAppearance) -> Painted {
    let settings = crate::settings_directory();
    let mut preferences = GpuiAppearancePreferences::open(settings.path()).unwrap();
    preferences.change(|appearance| *appearance = from).unwrap();
    let mut painter = Painter::new();
    painter.cx.update(|cx| cx.set_global(preferences));
    painter.paint_after(
        size(px(400.), px(300.)),
        |window, cx| {
            let theme = GpuiWindowTheme::observe(window, cx);
            let options = EditorOptions {
                id: "name".into(),
                label: "Name".into(),
                placeholder: "Enter a name".into(),
                input: InputKind::Text,
            };
            let editor = BoxedField::editor(options, "Home music".into(), theme, window, cx);
            editor.update(cx, |editor, _| editor.freeze_caret());
            editor.focus_handle(cx).focus(window, cx);
            cx.new(|_| OneField(editor))
        },
        |cx| {
            cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
                preferences.change(|appearance| *appearance = to).unwrap();
            });
        },
    )
}

#[test]
fn an_open_field_follows_the_theme() {
    let light = GpuiAppearance { mode: GpuiAppearanceMode::Light, ..GpuiAppearance::default() };
    let dark_orchid = GpuiAppearance {
        mode: GpuiAppearanceMode::Dark,
        accent: AccentChoice::Orchid,
        ..GpuiAppearance::default()
    };
    let fresh = painted(dark_orchid, dark_orchid);
    assert_ne!(painted(light, light), fresh, "the two themes paint the field alike");
    assert_eq!(painted(light, dark_orchid), fresh);
}
