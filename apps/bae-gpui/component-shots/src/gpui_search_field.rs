use bae_gpui_bae_kit::{text, text_direction::TextDirection, theme::GpuiWindowTheme};
use bae_gpui_components::{GpuiSearchField, SearchFieldKind};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};
use SearchFieldKind::{Filter, Inline, Search};

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.search-field.search", |w, cx| draw(Search, "", false, true, w, cx)),
    component("gpui.component.search-field.search-typed", |w, cx| {
        draw(Search, "Low Tide", false, true, w, cx)
    }),
    component("gpui.component.search-field.search-long", |w, cx| {
        draw(Search, "Low Tide Hours by Mara Quill and the harbor recordings", false, true, w, cx)
    }),
    component("gpui.component.search-field.search-focused", |w, cx| {
        draw(Search, "Low Tide", true, true, w, cx)
    }),
    component("gpui.component.search-field.filter", |w, cx| draw(Filter, "", false, true, w, cx)),
    component("gpui.component.search-field.filter-typed", |w, cx| {
        draw(Filter, "Low Tide", false, true, w, cx)
    }),
    component("gpui.component.search-field.filter-off", |w, cx| {
        draw(Filter, "", false, false, w, cx)
    }),
    component("gpui.component.search-field.inline", |w, cx| draw(Inline, "", false, true, w, cx)),
    component("gpui.component.search-field.inline-typed", |w, cx| {
        draw(Inline, "Low Tide", false, true, w, cx)
    }),
];

fn draw(
    kind: SearchFieldKind,
    value: &str,
    focused: bool,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    let label = if kind == Search {
        text!(strings, Localizable, "Search")
    } else {
        text!(strings, Localizable, "Filter")
    };
    let options = EditorOptions {
        id: "search".into(),
        label: label.clone().into(),
        placeholder: label.into(),
        input: InputKind::Text,
    };
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let field = cx.new(|cx| {
        GpuiSearchField::new(
            kind,
            options,
            value.to_owned(),
            theme,
            TextDirection::LeftToRight,
            window,
            cx,
        )
    });
    let editor = field.read(cx).editor().clone();
    editor.update(cx, |editor, cx| {
        editor.freeze_caret();
        editor.set_enabled(enabled, window, cx);
        if focused {
            gpui::Focusable::focus_handle(editor, cx).focus(window, cx);
        }
    });
    preview(div().w(px(300.)).child(field))
}
