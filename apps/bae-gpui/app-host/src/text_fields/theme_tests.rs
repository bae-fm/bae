//! An open field paints as one opened in the window's current theme.

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_components::{GpuiPinField, GpuiSearchField, SearchFieldKind};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, size, App, AppContext, BorrowAppContext, Context, Entity, Focusable, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::{
    painted_scene::{Painted, Painter},
    test_strings::english,
};

/// One field in a window. The view does not observe the theme, so the window redraws only when
/// the field hears the change itself.
struct OneField<V>(Entity<V>);

impl<V: Render> Render for OneField<V> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_4().w(px(332.)).child(self.0.clone())
    }
}

/// What the field that `build` makes paints in a window that opened in `from` and then took `to`.
fn painted<V: Render>(
    from: GpuiAppearance,
    to: GpuiAppearance,
    build: fn(Entity<GpuiWindowTheme>, &mut Window, &mut App) -> Entity<V>,
) -> Painted {
    let settings = crate::settings_directory();
    let mut preferences = GpuiAppearancePreferences::open(settings.path()).unwrap();
    preferences.change(|appearance| *appearance = from).unwrap();
    let mut painter = Painter::new();
    painter.cx.update(|cx| cx.set_global(preferences));
    painter.paint_after(
        size(px(400.), px(300.)),
        |window, cx| {
            let theme = GpuiWindowTheme::observe(window, cx);
            let field = build(theme, window, cx);
            cx.new(|_| OneField(field))
        },
        |cx| {
            cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
                preferences.change(|appearance| *appearance = to).unwrap();
            });
        },
    )
}

fn assert_an_open_field_follows<V: Render>(
    from: GpuiAppearance,
    to: GpuiAppearance,
    build: fn(Entity<GpuiWindowTheme>, &mut Window, &mut App) -> Entity<V>,
) {
    let fresh = painted(to, to, build);
    assert_ne!(painted(from, from, build), fresh, "the two themes paint the field alike");
    assert_eq!(painted(from, to, build), fresh);
}

fn light() -> GpuiAppearance {
    GpuiAppearance { mode: GpuiAppearanceMode::Light, ..GpuiAppearance::default() }
}

fn dark() -> GpuiAppearance {
    GpuiAppearance { mode: GpuiAppearanceMode::Dark, ..GpuiAppearance::default() }
}

fn options() -> EditorOptions {
    EditorOptions {
        id: "name".into(),
        label: "Name".into(),
        placeholder: "Enter a name".into(),
        input: InputKind::Text,
    }
}

/// A focused boxed field, which shows its caret.
fn boxed(theme: Entity<GpuiWindowTheme>, window: &mut Window, cx: &mut App) -> Entity<TextEditor> {
    let editor = BoxedField::editor(options(), "Home music".into(), theme, window, cx);
    editor.update(cx, |editor, _| editor.freeze_caret());
    editor.focus_handle(cx).focus(window, cx);
    editor
}

#[test]
fn a_field_follows_the_appearance() {
    assert_an_open_field_follows(light(), dark(), boxed);
}

#[test]
fn a_selection_follows_the_accent() {
    let orchid = GpuiAppearance { accent: AccentChoice::Orchid, ..light() };
    assert_an_open_field_follows(light(), orchid, |theme, window, cx| {
        let editor = boxed(theme, window, cx);
        editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
        editor
    });
}

#[test]
fn a_search_field_follows_the_appearance() {
    assert_an_open_field_follows(light(), dark(), |theme, window, cx| {
        let field = cx.new(|cx| {
            GpuiSearchField::new(
                SearchFieldKind::Search,
                options(),
                "Home music".into(),
                theme,
                TextDirection::LeftToRight,
                window,
                cx,
            )
        });
        let editor = field.read(cx).editor().clone();
        editor.update(cx, |editor, _| editor.freeze_caret());
        editor.focus_handle(cx).focus(window, cx);
        field
    });
}

#[test]
fn a_pin_field_follows_the_appearance() {
    assert_an_open_field_follows(light(), dark(), |theme, window, cx| {
        let editor = GpuiPinField::new("pin", "12".into(), 4, theme, &english(), window, cx).editor;
        editor.focus_handle(cx).focus(window, cx);
        editor
    });
}
