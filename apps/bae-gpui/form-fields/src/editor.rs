use std::{ops::Range, time::Duration};

use bae_gpui_bae_kit::theme::{
    AppearanceColor, GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSize,
    ThemeSpace,
};
use bae_gpui_bae_kit_views::Pasteboard;
use gpui::prelude::*;
use gpui::{
    px, App, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, Font,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, SharedString, Subscription, Task, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    editor_layout::EditorLayout,
    text_buffer::{from_utf16, to_utf16, InputKind, Selection, TextBuffer},
    FieldChrome,
};

mod element;
mod input;
mod keys;

use keys::bind_keys;
pub use keys::{Copy, Cut, Delete, Paste, PastePlainText, Redo, SelectAll, Undo, EDITOR_CONTEXT};

/// Accepted changes and focus actions from a field.
#[derive(Clone, Copy)]
pub enum EditorEvent {
    /// The person changed the text; `inserted` when they put text in, rather than deleting it or
    /// stepping through the edit history.
    Edited {
        inserted: bool,
    },
    Submitted,
    Escaped,
    Blurred,
}

pub struct EditorOptions {
    pub id: SharedString,
    pub label: SharedString,
    pub placeholder: SharedString,
    pub input: InputKind,
}

/// The colours of the words that a parent gives its field: while the field takes typing and
/// while it is off.
#[derive(Clone, Copy)]
struct ParentInks {
    on: gpui::Rgba,
    off: gpui::Rgba,
}

pub struct TextEditor {
    options: EditorOptions,
    buffer: TextBuffer,
    focus: FocusHandle,
    enabled: bool,
    escape: bool,
    submit: bool,
    dragging: bool,
    chrome: FieldChrome,
    invalid: bool,
    search: bool,
    pin: Option<usize>,
    freeze_caret: bool,
    show_caret: bool,
    blink: Option<Task<()>>,
    empty_mark: bool,
    fits_value: Option<Pixels>,
    pub(super) color: AppearanceColor,
    /// Set by a parent that colours the words itself.
    parent_inks: Option<ParentInks>,
    font: Option<Font>,
    _focus: Subscription,
    theme: Entity<GpuiWindowTheme>,
    pub(super) style: GpuiThemeTextStyle,
    pub(super) layout: Option<EditorLayout>,
    _blur: Subscription,
}

impl TextEditor {
    pub fn new(
        options: EditorOptions,
        text: String,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        bind_keys(cx);
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle().tab_stop(true);
        let on_focus = cx.on_focus(&focus, window, Self::focused);
        let blur = cx.on_blur(&focus, window, Self::blur);
        Self {
            buffer: TextBuffer::new(options.input, text),
            options,
            theme,
            style: GpuiThemeTextStyle::BODY,
            focus,
            enabled: true,
            escape: false,
            submit: false,
            dragging: false,
            chrome: FieldChrome::Bare,
            invalid: false,
            search: false,
            pin: None,
            freeze_caret: false,
            show_caret: true,
            blink: None,
            empty_mark: false,
            fits_value: None,
            color: GpuiThemeColor::TEXT_PRIMARY,
            parent_inks: None,
            font: None,
            _focus: on_focus,
            layout: None,
            _blur: blur,
        }
    }

    pub fn text(&self) -> &str {
        &self.buffer.accepted().text
    }

    pub fn set_text(&mut self, text: String, window: &Window, cx: &mut Context<Self>) {
        if self.text() != text {
            self.buffer.set_text(text);
            window.notify_text_input_changed(&self.focus);
            cx.notify();
        }
    }

    /// Puts `completion` in place of the text, as an edit the person can undo, with `selected`
    /// selected, in UTF-16 units. No [`EditorEvent::Edited`] follows: the caller made the edit.
    pub fn complete(
        &mut self,
        completion: &str,
        selected: Range<usize>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let all = 0..self.display_text().encode_utf16().count();
        self.buffer.replace(Some(all), completion);
        self.changed(None, window, cx);
        let range = from_utf16(self.display_text(), selected);
        self.select(Selection { anchor: range.start, head: range.end }, window, cx);
    }

    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled == enabled {
            return;
        }
        self.enabled = enabled;
        if !enabled {
            self.cancel_preedit(window, cx);
            if self.focus.is_focused(window) {
                window.blur(cx);
            }
        }
        cx.notify();
    }

    pub fn set_escape_handler(&mut self) {
        self.escape = true;
    }

    pub fn set_submit_handler(&mut self) {
        self.submit = true;
    }

    pub fn set_chrome(&mut self, chrome: FieldChrome) {
        self.chrome = chrome;
    }

    pub fn set_invalid(&mut self, invalid: bool, cx: &mut Context<Self>) {
        if self.invalid != invalid {
            self.invalid = invalid;
            cx.notify();
        }
    }

    pub fn set_pin_cells(&mut self) {
        let InputKind::Digits(cells @ (4 | 6)) = self.kind() else {
            panic!("PIN fields use four or six digits");
        };
        self.pin = Some(cells);
    }

    pub(super) fn pin_cells(&self) -> Option<usize> {
        self.pin
    }

    /// The theme of the field's window.
    pub(super) fn theme(&self, cx: &App) -> GpuiTheme {
        self.theme.read(cx).theme()
    }

    pub(super) fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_search(&mut self, color: AppearanceColor) {
        self.search = true;
        self.color = color;
    }

    /// Take the name and colours of a field whose look follows what its
    /// parent shows. The parent calls this while it draws, before the field
    /// draws. Off, such a field shows `off` and does not dim.
    pub fn follow_look(&mut self, label: SharedString, on: gpui::Rgba, off: gpui::Rgba) {
        self.options.label = label;
        self.parent_inks = Some(ParentInks { on, off });
    }

    /// The colour of the field's words.
    pub(super) fn ink(&self, theme: GpuiTheme) -> gpui::Rgba {
        match self.parent_inks {
            Some(inks) if self.enabled => inks.on,
            Some(inks) => inks.off,
            None => theme.color(self.color),
        }
    }

    /// Take the field's name and placeholder, as when the language changes.
    pub fn set_words(&mut self, label: SharedString, hint: SharedString, cx: &mut Context<Self>) {
        if self.options.label != label || self.options.placeholder != hint {
            (self.options.label, self.options.placeholder) = (label, hint);
            cx.notify();
        }
    }

    pub fn set_empty_mark(&mut self) {
        self.empty_mark = true;
    }

    /// Makes the field as wide as its value, up to the width its column gives it, and
    /// `empty_width` while it has none.
    pub fn set_fits_value(&mut self, empty_width: Pixels) {
        self.fits_value = Some(empty_width);
    }

    pub fn set_text_color(&mut self, color: AppearanceColor) {
        self.color = color;
    }

    /// Whether the field cuts a value that is too long for it with an ellipsis.
    pub(super) fn cuts_long_value(&self, window: &Window) -> bool {
        self.chrome == FieldChrome::Inline && !self.is_focused(window)
    }

    /// The words that give a field that fits its value its width, the caret's room after them.
    fn width_from_value(&self, empty_width: Pixels, window: &Window) -> gpui::Div {
        let text = self.display_text();
        let words = if text.is_empty() { self.placeholder(window) } else { text };
        let inset = ThemeSpace::COMPACT * 2.;
        gpui::div()
            .invisible()
            .min_w(if text.is_empty() { empty_width - inset } else { px(0.) })
            .overflow_hidden()
            .whitespace_nowrap()
            .pr(px(1.))
            .font(self.font())
            .text_size(self.style.size)
            .line_height(self.text_height())
            .h(self.text_height())
            .child(words.to_owned())
    }

    pub fn freeze_caret(&mut self) {
        self.freeze_caret = true;
        self.show_caret = true;
        self.blink = None;
    }

    pub(super) fn shows_caret(&self) -> bool {
        self.show_caret
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_font(&mut self, font: Font) {
        self.font = Some(font);
    }

    pub(super) fn font(&self) -> Font {
        self.font.clone().unwrap_or_else(|| self.style.font())
    }

    pub fn set_text_style(&mut self, style: GpuiThemeTextStyle) {
        self.style = style;
    }

    pub fn focus_and_select(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled {
            self.focus.focus(window, cx);
            self.select_all(window, cx);
        }
    }

    pub fn cancel_preedit(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.buffer.cancel() {
            self.changed(None, window, cx);
        }
    }

    fn focused(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.restart_caret(window, cx);
        cx.notify();
    }

    fn restart_caret(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.show_caret = true;
        self.blink = None;
        if self.freeze_caret
            || cx.reduce_motion()
            || self.pin.is_some()
            || !self.is_focused(window)
            || !self.selection().range().is_empty()
        {
            return;
        }
        let executor = cx.background_executor().clone();
        self.blink = Some(cx.spawn_in(window, async move |editor, cx| loop {
            executor.timer(Duration::from_millis(500)).await;
            if cx
                .update(|window, cx| {
                    editor
                        .update(cx, |editor, cx| {
                            if !editor.is_focused(window) {
                                return false;
                            }
                            editor.show_caret = !editor.show_caret;
                            cx.notify();
                            true
                        })
                        .unwrap_or(false)
                })
                .ok()
                != Some(true)
            {
                break;
            }
        }));
    }

    fn blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dragging = false;
        self.blink = None;
        self.cancel_preedit(window, cx);
        cx.emit(EditorEvent::Blurred);
        cx.notify();
    }

    /// The field box height, including its text inset, used to align a row label.
    pub fn height(&self) -> Pixels {
        match self.chrome {
            FieldChrome::Boxed => ThemeSize::FIELD,
            FieldChrome::Multiline => self.text_height() + ThemeSpace::RELATED * 2.,
            FieldChrome::Inline => {
                (self.text_height() + ThemeSpace::LINE * 2. + px(2.)).max(px(22.))
            }
            FieldChrome::Bare => self.text_height(),
            FieldChrome::Inset => self.text_height() + ThemeSpace::HAIRLINE * 2.,
        }
    }

    fn text_height(&self) -> Pixels {
        let line = self.style.line_height.unwrap_or(px(20.));
        if matches!(self.kind(), InputKind::Multiline | InputKind::GroupedCode) {
            (line * self.display_text().split('\n').count()).max(px(60.))
        } else {
            line
        }
    }

    pub(super) fn selection(&self) -> Selection {
        self.buffer.visible().selection
    }

    pub(super) fn marked(&self) -> Option<Range<usize>> {
        self.buffer.marked()
    }

    pub(super) fn display_text(&self) -> &str {
        &self.buffer.visible().text
    }

    pub(super) fn placeholder(&self, window: &Window) -> &str {
        if self.empty_mark && self.is_focused(window) {
            ""
        } else {
            &self.options.placeholder
        }
    }

    pub(super) fn kind(&self) -> InputKind {
        self.buffer.kind()
    }

    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.enabled && self.focus.is_focused(window)
    }

    fn changed(&mut self, event: Option<EditorEvent>, window: &Window, cx: &mut Context<Self>) {
        self.restart_caret(window, cx);
        window.notify_text_input_changed(&self.focus);
        if let Some(event) = event {
            cx.emit(event);
        }
        cx.notify();
    }

    fn select(&mut self, selection: Selection, window: &Window, cx: &mut Context<Self>) {
        if self.selection() != selection {
            self.buffer.select(selection);
            self.restart_caret(window, cx);
            window.notify_text_selection_changed(&self.focus);
            cx.notify();
        }
    }

    fn select_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.select(Selection { anchor: 0, head: self.display_text().len() }, window, cx);
    }

    fn adjacent(&self, offset: usize, right: bool) -> usize {
        let text = self.display_text();
        let mut boundaries = text.grapheme_indices(true).map(|(byte, _)| byte);
        if right {
            boundaries.find(|byte| *byte > offset).unwrap_or(text.len())
        } else {
            boundaries.rev().find(|byte| *byte < offset).unwrap_or(0)
        }
    }

    fn move_cursor(&mut self, right: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let range = selection.range();
        let head = if extend || range.is_empty() {
            self.adjacent(selection.head, right)
        } else if right {
            range.end
        } else {
            range.start
        };
        let anchor = if extend { selection.anchor } else { head };
        self.select(Selection { anchor, head }, window, cx);
    }

    fn move_vertical(&mut self, down: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if !matches!(self.kind(), InputKind::Multiline | InputKind::GroupedCode) {
            cx.propagate();
            return;
        }
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let head = self
            .layout
            .as_ref()
            .map_or(selection.head, |layout| layout.vertical_neighbor(selection.head, down));
        let anchor = if extend { selection.anchor } else { head };
        self.select(Selection { anchor, head }, window, cx);
    }

    fn line_end(&mut self, end: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let head = self.selection().head;
        let text = self.display_text();
        let offset = if end {
            text[head..].find('\n').map_or(text.len(), |offset| head + offset)
        } else {
            text[..head].rfind('\n').map_or(0, |offset| offset + 1)
        };
        self.select(Selection::caret(offset), window, cx);
    }

    fn delete(&mut self, right: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let mut range = selection.range();
        if range.is_empty() {
            let mut offset = self.adjacent(selection.head, right);
            if self.kind() == InputKind::GroupedCode {
                let separator = if right { selection.head } else { offset };
                if self.text().as_bytes().get(separator) == Some(&b' ') {
                    offset = self.adjacent(offset, right);
                }
            }
            range = offset.min(selection.head)..offset.max(selection.head);
        }
        if !range.is_empty() {
            let range = to_utf16(self.text(), range);
            let edited = self.buffer.replace(Some(range), "");
            let event = edited.then_some(EditorEvent::Edited { inserted: false });
            self.changed(event, window, cx);
        }
    }

    fn history(&mut self, redo: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_none() {
            let edited = if redo { self.buffer.redo() } else { self.buffer.undo() };
            if edited {
                self.changed(Some(EditorEvent::Edited { inserted: false }), window, cx);
            }
        }
    }

    fn copy(&mut self, cut: bool, window: &Window, cx: &mut Context<Self>) {
        let range = self.selection().range();
        if self.kind() == InputKind::Secret || range.is_empty() || self.marked().is_some() {
            return;
        }
        Pasteboard::copy(&self.text()[range], cx);
        if cut {
            self.delete(false, window, cx);
        }
    }

    fn paste_from_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked().is_none() {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                self.replace_text_in_range(None, &text, window, cx);
            }
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        if self.kind() == InputKind::Multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        } else if self.submit {
            cx.emit(EditorEvent::Submitted);
        } else {
            cx.propagate();
        }
    }

    fn escape(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            self.cancel_preedit(window, cx);
        } else if self.escape {
            cx.emit(EditorEvent::Escaped);
        } else {
            cx.propagate();
        }
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        window.request_virtual_keyboard();
        self.cancel_preedit(window, cx);
        self.dragging = true;
        if event.click_count >= 3 {
            self.select_all(window, cx);
        } else {
            self.mouse_select(event.position, event.modifiers.shift, window, cx);
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragging && event.dragging() {
            self.mouse_select(event.position, true, window, cx);
        }
    }

    fn mouse_select(
        &mut self,
        point: Point<Pixels>,
        extend: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let head = self.layout.as_ref().map_or(0, |layout| layout.index_at(point));
        let head = head.min(self.display_text().len());
        let head = self
            .display_text()
            .grapheme_indices(true)
            .map(|(offset, _)| offset)
            .chain(std::iter::once(self.display_text().len()))
            .take_while(|offset| *offset <= head)
            .last()
            .unwrap_or(0);
        let anchor = if extend { self.selection().anchor } else { head };
        self.select(Selection { anchor, head }, window, cx);
    }
}

impl Focusable for TextEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<EditorEvent> for TextEditor {}
