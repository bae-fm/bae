use std::ops::Range;

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    shot_elements::{observed, Role as ShotRole, Semantics},
    Pasteboard,
};
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, FocusHandle, HighlightStyle, Hsla,
    InteractiveElement, IntoElement, MouseButton, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, StyledText, TextLayout, Window,
};

use crate::LineCut;

/// The mark over selected text, which shows what is under it.
pub(crate) fn selection_mark(theme: GpuiTheme) -> Hsla {
    theme.accent().opacity(0.25).into()
}

/// Read-only text with pointer selection and the desktop copy shortcut.
#[derive(IntoElement)]
pub struct SelectableText {
    pub id: ElementId,
    pub text: SharedString,
    pub cut: Option<LineCut>,
    pub single_line: bool,
    pub theme: GpuiTheme,
}

struct Selection {
    focus: FocusHandle,
    text: SharedString,
    anchor: usize,
    end: usize,
    dragging: bool,
}

impl Selection {
    fn range(&self) -> Range<usize> {
        self.anchor.min(self.end)..self.anchor.max(self.end)
    }

    /// Takes `text` in place of other words, with none of it selected. The same words keep their
    /// selection.
    fn show(&mut self, text: &SharedString) {
        if self.text != *text {
            self.text = text.clone();
            self.anchor = 0;
            self.end = 0;
            self.dragging = false;
        }
    }

    /// Starts a drag at `index`, selecting from there, or from where the selection starts when
    /// the press `extends` it.
    fn press(&mut self, index: usize, extends: bool) {
        if !extends {
            self.anchor = index;
        }
        self.end = index;
        self.dragging = true;
    }

    /// Ends the selection at `index` while a drag runs. Returns whether the selection changed.
    fn drag_to(&mut self, index: usize) -> bool {
        let moved = self.dragging && self.end != index;
        if moved {
            self.end = index;
        }
        moved
    }

    fn release(&mut self) {
        self.dragging = false;
    }

    fn select_all(&mut self) {
        self.anchor = 0;
        self.end = self.text.len();
    }
}

impl RenderOnce for SelectableText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| Selection {
            focus: cx.focus_handle(),
            text: self.text.clone(),
            anchor: 0,
            end: 0,
            dragging: false,
        });
        state.update(cx, |selection, _| selection.show(&self.text));
        let selection = state.read(cx);
        let focus = selection.focus.clone();
        let range = selection.range();
        let highlights = (!range.is_empty() && focus.is_focused(window)).then_some((
            range,
            HighlightStyle {
                background_color: Some(selection_mark(self.theme)),
                ..Default::default()
            },
        ));
        let text = StyledText::new(self.text.clone()).with_highlights(highlights);
        let layout = text.layout().clone();
        let cut = self.cut;
        let press = state.clone();
        let press_layout = layout.clone();
        let drag = state.clone();
        let release = state.clone();
        let release_outside = state.clone();
        let debug_id = self.id.to_string();
        let mut semantics = Semantics::new(ShotRole::Text, "Text");
        semantics.label = Some(self.text.to_string());
        semantics.text = Some(window.text_style());
        div()
            .id(self.id)
            .debug_selector(|| debug_id)
            .role(Role::Label)
            .aria_value(self.text)
            .track_focus(&focus)
            .cursor_text()
            .when(self.single_line, |text| text.whitespace_nowrap())
            .when_some(self.cut, |text, cut| {
                text.min_w_0().overflow_hidden().whitespace_nowrap().text_overflow(cut.overflow())
            })
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                press.update(cx, |selection, cx| {
                    let index = source_index(&press_layout, &selection.text, cut, event.position);
                    selection.press(index, event.modifiers.shift);
                    cx.notify();
                });
            })
            .on_mouse_move(move |event, _, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    drag.update(cx, |selection, cx| {
                        let index = source_index(&layout, &selection.text, cut, event.position);
                        if selection.drag_to(index) {
                            cx.notify();
                        }
                    });
                }
            })
            .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                release.update(cx, |selection, _| selection.release());
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                release_outside.update(cx, |selection, _| selection.release());
            })
            .on_key_down(move |event, window, cx| {
                if !focus.is_focused(window)
                    || event.keystroke.modifiers != gpui::Modifiers::secondary_key(cx)
                {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "a" => state.update(cx, |selection, cx| {
                        selection.select_all();
                        cx.notify();
                    }),
                    "c" => {
                        let selection = state.read(cx);
                        let range = selection.range();
                        if !range.is_empty() {
                            let text = TextDirection::without_isolates(&selection.text[range]);
                            Pasteboard::copy(&text, cx);
                        }
                    }
                    _ => return,
                }
                cx.stop_propagation();
            })
            .child(observed(text, semantics, cx))
    }
}

fn source_index(
    layout: &TextLayout,
    source: &str,
    cut: Option<LineCut>,
    position: gpui::Point<gpui::Pixels>,
) -> usize {
    let index = layout.index_for_position(position).unwrap_or_else(|index| index);
    let Some(cut) = cut else {
        return source.floor_char_boundary(index.min(source.len()));
    };

    // GPUI's hit testing reports offsets in the displayed string after truncation.
    let visible = layout.text();
    if visible == source {
        return source.floor_char_boundary(index.min(source.len()));
    }
    let ellipsis = match cut {
        LineCut::Prose => visible.strip_suffix('…').map(str::len),
        LineCut::FileName => visible.match_indices('…').find_map(|(offset, ellipsis)| {
            (source.starts_with(&visible[..offset])
                && source.ends_with(&visible[offset + ellipsis.len()..]))
            .then_some(offset)
        }),
    };
    let Some(ellipsis) = ellipsis else {
        return source.floor_char_boundary(index.min(source.len()));
    };
    let suffix_start = ellipsis + '…'.len_utf8();
    let index = if index >= suffix_start {
        source.len() - (visible.len() - suffix_start) + index - suffix_start
    } else {
        index.min(ellipsis)
    };
    source.floor_char_boundary(index.min(source.len()))
}
