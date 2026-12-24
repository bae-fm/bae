//! What a field's editor draws and the actions it takes.

use bae_gpui_bae_kit::theme::ThemeOpacity;
use bae_gpui_bae_kit_views::{control::ControlElement, shot_elements};
use gpui::prelude::*;
use gpui::{
    canvas, AccessibleAction, Context, CursorStyle, ElementInputHandler, InteractiveElement,
    IntoElement, MouseButton, Render, Role, StatefulInteractiveElement, Styled, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{
    keys::{
        Backspace, Copy, Cut, Delete, Down, End, Escape, ExtendDown, ExtendLeft, ExtendRight,
        ExtendUp, Home, Left, Paste, PastePlainText, Redo, Right, SelectAll, Submit, Undo, Up,
        EDITOR_CONTEXT,
    },
    TextEditor,
};
use crate::{editor_layout::EditorLayout, pin_cells, text_buffer::InputKind};

impl Render for TextEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let role = match self.kind() {
            InputKind::Secret => Role::PasswordInput,
            InputKind::Multiline | InputKind::GroupedCode => Role::MultilineTextInput,
            _ if self.search => Role::SearchInput,
            _ => Role::TextInput,
        };
        let theme = self.theme(cx);
        let id = self.options.id.clone();
        let entity = cx.entity();
        let text = canvas(
            move |bounds, window, cx| EditorLayout::new(entity.read(cx), bounds, window, cx),
            {
                let entity = cx.entity();
                move |bounds, layout: EditorLayout, window, cx| {
                    entity.update(cx, |editor, cx| {
                        layout.paint(editor, window, cx);
                        if editor.is_focused(window) {
                            window.handle_input(
                                &editor.focus,
                                ElementInputHandler::new(bounds, entity.clone()),
                                cx,
                            );
                        }
                        editor.layout = Some(layout);
                    });
                }
            },
        )
        .w_full()
        .h(self.text_height());

        let value = if self.kind() == InputKind::Secret {
            "•".repeat(self.text().graphemes(true).count())
        } else {
            self.text().to_owned()
        };
        let native = if self.kind() == InputKind::Secret { "PasswordInput" } else { "TextInput" };
        let mut semantics = shot_elements::Semantics::new(shot_elements::Role::Field, native);
        semantics.label = Some(self.options.label.to_string());
        semantics.value = Some(value.clone());
        semantics.placeholder = Some(self.placeholder(window).to_owned());
        semantics.enabled = self.enabled;
        semantics.focused = Some(self.is_focused(window));
        semantics.text = Some(gpui::TextStyle {
            font_family: self.style.family.into(),
            font_size: self.style.size.into(),
            font_weight: self.style.weight,
            color: self.ink(theme).into(),
            ..Default::default()
        });
        if self.kind() != InputKind::Secret && !self.selection().range().is_empty() {
            semantics.selection = Some(self.display_text()[self.selection().range()].to_owned());
        }
        let content = if let Some(cells) = self.pin {
            gpui::div()
                .relative()
                .child(pin_cells::element(self, cells, window, cx))
                .child(text.absolute().inset_0().h_full())
                .into_any_element()
        } else if let Some(empty_width) = self.fits_value {
            gpui::div()
                .relative()
                .min_w_0()
                .child(self.width_from_value(empty_width, window))
                .child(text.absolute().inset_0())
                .into_any_element()
        } else {
            text.into_any_element()
        };
        let ring = self.chrome.ring(theme, self.is_focused(window), self.invalid);
        let element =
            self.chrome
                .element(theme, self.enabled, self.is_focused(window), self.invalid)
                .when(self.pin.is_none() && self.fits_value.is_none(), |view| view.w_full())
                .min_w_0()
                .id(self.options.id.clone())
                .debug_selector(move || id.to_string())
                .accessibility_id(self.options.id.clone())
                .role(role)
                .aria_label(self.options.label.clone())
                .aria_value(value)
                .when(!self.enabled && self.parent_inks.is_none(), |view| {
                    view.opacity(ThemeOpacity::OFF)
                })
                .child(content)
                .when(self.enabled, |view| {
                    view.track_focus(&self.focus)
                        .key_context(EDITOR_CONTEXT)
                        .cursor(CursorStyle::IBeam)
                        .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
                        .on_mouse_move(cx.listener(Self::mouse_move))
                        .on_mouse_up_out(
                            MouseButton::Left,
                            cx.listener(|editor, _, _, _| editor.dragging = false),
                        )
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|editor, _, _, _| editor.dragging = false),
                        )
                        .on_a11y_action(AccessibleAction::Focus, {
                            let focus = self.focus.clone();
                            move |_, window, cx| focus.focus(window, cx)
                        })
                        .on_action(cx.listener(|editor, _: &Up, window, cx| {
                            editor.move_vertical(false, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Down, window, cx| {
                            editor.move_vertical(true, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendUp, window, cx| {
                            editor.move_vertical(false, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendDown, window, cx| {
                            editor.move_vertical(true, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Left, window, cx| {
                            editor.move_cursor(false, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Right, window, cx| {
                            editor.move_cursor(true, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendLeft, window, cx| {
                            editor.move_cursor(false, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendRight, window, cx| {
                            editor.move_cursor(true, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Home, window, cx| {
                            editor.line_end(false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &End, window, cx| {
                            editor.line_end(true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &SelectAll, window, cx| {
                            if editor.marked().is_none() {
                                editor.select_all(window, cx);
                            }
                        }))
                        .on_action(cx.listener(|editor, _: &Backspace, window, cx| {
                            editor.delete(false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Delete, window, cx| {
                            editor.delete(true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Copy, window, cx| {
                            editor.copy(false, window, cx)
                        }))
                        .on_action(
                            cx.listener(|editor, _: &Cut, window, cx| {
                                editor.copy(true, window, cx)
                            }),
                        )
                        .on_action(cx.listener(|editor, _: &Paste, window, cx| {
                            editor.paste_from_clipboard(window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &PastePlainText, window, cx| {
                            editor.paste_from_clipboard(window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Undo, window, cx| {
                            editor.history(false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Redo, window, cx| {
                            editor.history(true, window, cx)
                        }))
                        .on_action(
                            cx.listener(|editor, _: &Submit, window, cx| editor.submit(window, cx)),
                        )
                        .on_action(
                            cx.listener(|editor, _: &Escape, window, cx| editor.escape(window, cx)),
                        )
                });
        let enabled = self.enabled;
        ControlElement::state(element, enabled).ringed(ring).observed(semantics, cx)
    }
}
