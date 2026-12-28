//! What a field's editor draws and the actions it takes.

use std::{cell::OnceCell, rc::Rc};

use bae_gpui_bae_kit::theme::ThemeOpacity;
use bae_gpui_bae_kit_views::{control::ControlElement, shot_elements};
use gpui::prelude::*;
use gpui::{
    canvas, px, relative, size, AccessibleAction, App, AvailableSpace, Bounds, Context,
    CursorStyle, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton, Pixels, Render,
    Role, StatefulInteractiveElement, Style, Styled, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{
    keys::{
        Backspace, Copy, Cut, Delete, Down, End, Escape, ExtendDown, ExtendEnd, ExtendHome,
        ExtendLeft, ExtendRight, ExtendTextEnd, ExtendTextStart, ExtendUp, Home, Left, Paste,
        PastePlainText, Redo, Right, SelectAll, Submit, TextEnd, TextStart, Undo, Up,
        EDITOR_CONTEXT,
    },
    TextEditor,
};
use crate::{
    editor_layout::{EditorLayout, ReadOutRuns},
    pin_cells,
    text_buffer::InputKind,
    FieldChrome,
};

impl Render for TextEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let role = match self.kind() {
            InputKind::Secret => Role::PasswordInput,
            InputKind::GroupedCode => Role::MultilineTextInput,
            _ if self.chrome == FieldChrome::Search => Role::SearchInput,
            _ => Role::TextInput,
        };
        let theme = self.theme(cx);
        let id = self.options.id.clone();
        let entity = cx.entity();
        // What a screen reader reads of the text by range, which the text's layout gives.
        let runs = Rc::<OnceCell<ReadOutRuns>>::default();
        let text = canvas(
            {
                let runs = runs.clone();
                move |bounds, window, cx| lay_out(entity.read(cx), &runs, bounds, window, cx)
            },
            {
                let entity = cx.entity();
                move |bounds, layout, window, cx| paint_text(&entity, bounds, layout, window, cx)
            },
        )
        .w_full()
        .h(self.text_height());

        // What the field shows, the text that an input method is composing with it.
        let value = if self.kind() == InputKind::Secret {
            "•".repeat(self.display_text().graphemes(true).count())
        } else {
            self.read_out(self.display_text())
        };
        let native = if self.kind() == InputKind::Secret { "PasswordInput" } else { "TextInput" };
        let mut semantics = shot_elements::Semantics::new(shot_elements::Role::Field, native);
        semantics.label = Some(self.options.label.to_string());
        semantics.value = Some(value.clone());
        semantics.placeholder = Some(self.placeholder(window).to_owned());
        semantics.enabled = self.enabled;
        let focused = self.is_focused(window);
        semantics.focused = Some(focused);
        semantics.text = Some(gpui::TextStyle {
            font_family: self.style.family.into(),
            font_size: self.style.size.into(),
            font_weight: self.style.weight,
            color: self.ink(theme).into(),
            ..Default::default()
        });
        // A field without focus draws no selection.
        if focused && self.kind() != InputKind::Secret && !self.selection().range().is_empty() {
            let selected = &self.display_text()[self.selection().range()];
            semantics.selection = Some(self.read_out(selected));
        }
        // A PIN's boxes are at the right edge of a right-to-left translation's field, which is
        // then as wide as its place.
        let fills = self.pin.is_none() || self.direction(cx).is_rtl();
        let content = if let Some(cells) = self.pin {
            gpui::div()
                .relative()
                .when(fills, |view| view.w_full())
                .child(pin_cells::element(self, cells, window, cx))
                .child(text.absolute().inset_0().h_full())
                .into_any_element()
        } else if let Some(empty_width) = self.fits_value {
            gpui::div()
                .relative()
                .min_w_0()
                .child(self.width_from_value(empty_width, self.direction(cx), window))
                .child(text.absolute().inset_0())
                .into_any_element()
        } else if self.chip_values().is_some() {
            WrappedText { editor: cx.entity(), runs: runs.clone() }.into_any_element()
        } else {
            text.into_any_element()
        };
        let frame_runs = runs.clone();
        let ring = self.chrome.ring(theme, self.is_focused(window), self.invalid);
        let element =
            self.chrome
                .element(
                    theme,
                    self.direction(cx),
                    self.enabled,
                    self.is_focused(window),
                    self.invalid,
                )
                .when(fills && self.fits_value.is_none(), |view| view.w_full())
                .min_w_0()
                .id(self.options.id.clone())
                .debug_selector(move || id.to_string())
                .accessibility_id(self.options.id.clone())
                .role(role)
                .aria_label(self.options.label.clone())
                .aria_value(value)
                .a11y_synthetic_children(move |builder| {
                    runs.get().expect("the field laid out its text").add_to(builder)
                })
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
                            cx.listener(|editor, _, _, cx| editor.mouse_up_out(cx)),
                        )
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|editor, _, window, cx| editor.mouse_up(window, cx)),
                        )
                        .on_a11y_action(AccessibleAction::Focus, {
                            let focus = self.focus.clone();
                            move |_, window, cx| focus.focus(window, cx)
                        })
                        .on_a11y_action(AccessibleAction::SetTextSelection, {
                            let editor = cx.entity();
                            let runs = frame_runs.clone();
                            move |data, window, cx| {
                                editor.update(cx, |editor, cx| {
                                    editor.screen_reader_selects(runs.get(), data, window, cx)
                                })
                            }
                        })
                        .on_a11y_action(AccessibleAction::SetValue, {
                            let editor = cx.entity();
                            move |data, window, cx| {
                                editor.update(cx, |editor, cx| {
                                    editor.screen_reader_sets_value(data, window, cx)
                                })
                            }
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
                            editor.line_end(false, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &End, window, cx| {
                            editor.line_end(true, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendHome, window, cx| {
                            editor.line_end(false, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendEnd, window, cx| {
                            editor.line_end(true, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &TextStart, window, cx| {
                            editor.text_end(false, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &TextEnd, window, cx| {
                            editor.text_end(true, false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendTextStart, window, cx| {
                            editor.text_end(false, true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &ExtendTextEnd, window, cx| {
                            editor.text_end(true, true, window, cx)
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
                        // Handled only while there is text to copy, which the *Edit*
                        // menu offers its commands by.
                        .when(self.copies(), |view| {
                            view.on_action(cx.listener(|editor, _: &Copy, window, cx| {
                                editor.copy(false, window, cx)
                            }))
                            .on_action(cx.listener(
                                |editor, _: &Cut, window, cx| editor.copy(true, window, cx),
                            ))
                        })
                        .on_action(cx.listener(|editor, _: &Paste, window, cx| {
                            editor.paste_from_clipboard(false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &PastePlainText, window, cx| {
                            editor.paste_from_clipboard(true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Undo, window, cx| {
                            editor.history(false, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Redo, window, cx| {
                            editor.history(true, window, cx)
                        }))
                        .on_action(cx.listener(|editor, _: &Submit, _, cx| editor.submit(cx)))
                        .on_action(
                            cx.listener(|editor, _: &Escape, window, cx| editor.escape(window, cx)),
                        )
                });
        let enabled = self.enabled;
        ControlElement::state(element, enabled).ringed(ring).observed(semantics, cx)
    }
}

/// Lays out the field's text in `bounds`, and while a screen reader reads the window, gives
/// `runs` what it reads of the text.
fn lay_out(
    editor: &TextEditor,
    runs: &OnceCell<ReadOutRuns>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
) -> EditorLayout {
    let layout = EditorLayout::new(editor, bounds, window, cx);
    if window.is_a11y_active() {
        runs.get_or_init(|| layout.read_out_runs(editor, window.scale_factor()));
    }
    layout
}

/// Paints the field's text where `layout` put it, and takes the system's typing while the field
/// has the keys.
fn paint_text(
    entity: &Entity<TextEditor>,
    bounds: Bounds<Pixels>,
    layout: EditorLayout,
    window: &mut Window,
    cx: &mut App,
) {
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

/// The text of a field with chips, which is as tall as the lines that its width gives it.
struct WrappedText {
    editor: Entity<TextEditor>,
    runs: Rc<OnceCell<ReadOutRuns>>,
}

impl Element for WrappedText {
    type RequestLayoutState = ();
    type PrepaintState = Option<EditorLayout>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let editor = self.editor.clone();
        let layout = window.request_measured_layout(style, move |known, available, window, cx| {
            let width = known.width.unwrap_or(match available.width {
                AvailableSpace::Definite(width) => width,
                AvailableSpace::MinContent => px(0.),
                AvailableSpace::MaxContent => Pixels::MAX,
            });
            let editor = editor.read(cx);
            let values = editor.chip_values().expect("a wrapped field has chips");
            let height = EditorLayout::chips_height(editor, values, width, window, cx);
            size(width, height)
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<EditorLayout> {
        Some(lay_out(self.editor.read(cx), &self.runs, bounds, window, cx))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        layout: &mut Option<EditorLayout>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = layout.take().expect("the field was laid out before it paints");
        paint_text(&self.editor, bounds, layout, window, cx);
    }
}
