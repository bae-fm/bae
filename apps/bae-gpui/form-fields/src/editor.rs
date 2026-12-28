use std::{borrow::Cow, ops::Range, rc::Rc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        AppearanceColor, GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSize,
        ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::Pasteboard;
use gpui::prelude::*;
use gpui::{
    px, App, ClipboardItem, Context, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, Font, MouseDownEvent, MouseMoveEvent, Pixels, Point, SharedString, Subscription,
    Task, Window,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    chips::{self, ChipValue, FieldPiece},
    editor_layout::EditorLayout,
    letter_order::LetterOrder,
    text_buffer::{to_utf16, Caret, InputKind, Selection, TextBuffer},
    FieldChrome,
};

mod element;
mod input;
mod keys;
mod screen_reader;

use keys::bind_keys;
pub use keys::{Copy, Cut, Delete, Paste, PastePlainText, Redo, SelectAll, Undo, EDITOR_CONTEXT};

/// The caret's width, the room for which a field that fits its value keeps after its words.
pub(super) const CARET_WIDTH: Pixels = ThemeSpace::HAIRLINE;

/// Accepted changes and focus actions from a field.
#[derive(Clone, Copy)]
pub enum EditorEvent {
    /// The person changed the text; `inserted` when they put text in, rather than deleting it,
    /// stepping through the edit history or setting the whole value through a screen reader or
    /// voice control, which a field does not complete.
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

/// What the pointer does between a press on the field and its release.
enum Press {
    /// Selects the text it is dragged over.
    Select,
    /// Holds a chip, until the text changes.
    Chip {
        /// Where the chip starts in the text.
        at: usize,
        /// Where the pointer has dragged it to, once it has moved.
        drop: Option<usize>,
    },
}

pub struct TextEditor {
    options: EditorOptions,
    /// The values the field draws as chips. None for a field of typed text alone.
    chips: Option<Rc<[ChipValue]>>,
    press: Option<Press>,
    buffer: TextBuffer,
    focus: FocusHandle,
    enabled: bool,
    escape: bool,
    submit: bool,
    chrome: FieldChrome,
    invalid: bool,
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
    /// The window's strings, whose translation says which side the text starts at.
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    pub(super) style: GpuiThemeTextStyle,
    pub(super) layout: Option<EditorLayout>,
    _blur: Subscription,
}

impl TextEditor {
    pub fn new(
        options: EditorOptions,
        text: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        bind_keys(cx);
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle().tab_stop(true);
        let on_focus = cx.on_focus(&focus, window, Self::focused);
        let blur = cx.on_blur(&focus, window, Self::blur);
        Self {
            buffer: TextBuffer::new(options.input, text),
            options,
            chips: None,
            press: None,
            strings,
            theme,
            style: GpuiThemeTextStyle::BODY,
            focus,
            enabled: true,
            escape: false,
            submit: false,
            chrome: FieldChrome::Bare,
            invalid: false,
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
            self.let_go_of_chip();
            self.buffer.set_text(text);
            window.notify_text_input_changed(&self.focus);
            cx.notify();
        }
    }

    /// Has the field draw `values` as chips among its typed text, on lines that wrap.
    pub fn set_chips(&mut self, values: Vec<ChipValue>, cx: &mut Context<Self>) {
        assert!(self.kind() == InputKind::Text, "only a text field takes chips");
        self.chips = Some(values.into());
        cx.notify();
    }

    pub(super) fn chip_values(&self) -> Option<&[ChipValue]> {
        self.chips.as_deref()
    }

    /// The typed text and chips of a field with chips.
    pub fn pieces(&self) -> Vec<FieldPiece> {
        chips::pieces(self.text())
    }

    pub fn set_pieces(&mut self, pieces: &[FieldPiece], window: &Window, cx: &mut Context<Self>) {
        self.set_text(chips::encode(pieces), window, cx);
    }

    /// Puts the chip of the value at `index` at the end, as an edit the person made.
    pub fn append_chip(&mut self, index: usize, window: &Window, cx: &mut Context<Self>) {
        let end = self.display_text().encode_utf16().count();
        let chip = chips::chip_char(index).to_string();
        let edited = self.in_own_step(|editor| editor.buffer.replace(Some(end..end), &chip));
        let event = edited.then_some(EditorEvent::Edited { inserted: true });
        self.changed(event, window, cx);
    }

    /// Makes `edit`, such as a paste, a cut, a drop or an added chip, a step of Undo of its own.
    fn in_own_step<T>(&mut self, edit: impl FnOnce(&mut Self) -> T) -> T {
        self.buffer.end_run();
        let made = edit(self);
        self.buffer.end_run();
        made
    }

    /// The words the field holds, each chip by its name.
    fn read_out(&self, text: &str) -> String {
        match &self.chips {
            Some(values) => chips::readable(text, values),
            None => text.to_owned(),
        }
    }

    /// Where a dragged chip would land.
    pub(super) fn drop_offset(&self) -> Option<usize> {
        match self.press {
            Some(Press::Chip { drop, .. }) => drop,
            Some(Press::Select) | None => None,
        }
    }

    /// Ends the hold of a chip, whose place in the text a change of the text moves.
    fn let_go_of_chip(&mut self) {
        if matches!(self.press, Some(Press::Chip { .. })) {
            self.press = None;
        }
    }

    /// Puts `completion` in place of the text the person just edited, with `selected` selected,
    /// in UTF-16 units. One Undo takes back the completion with that edit. No
    /// [`EditorEvent::Edited`] follows: the caller made the edit.
    pub fn complete(
        &mut self,
        completion: &str,
        selected: Range<usize>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.buffer.complete(completion, selected);
        self.changed(None, window, cx);
        window.notify_text_selection_changed(&self.focus);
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

    /// The direction of the translation that the window shows.
    pub(super) fn direction(&self, cx: &App) -> TextDirection {
        TextDirection::translated(self.strings.read(cx))
    }

    /// The theme of the field's window.
    pub(super) fn theme(&self, cx: &App) -> GpuiTheme {
        self.theme.read(cx).theme()
    }

    pub(super) fn invalid(&self) -> bool {
        self.invalid
    }

    pub fn set_search(&mut self, color: AppearanceColor) {
        self.chrome = FieldChrome::Search;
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
        self.chrome.cuts_long_value() && !self.is_focused(window)
    }

    /// The room for a value's words in a text box `width` wide. A field that fits its value
    /// keeps the caret's room after them, also while it cuts them, as its board does.
    pub(super) fn words_room(&self, width: Pixels, window: &Window) -> Pixels {
        match self.fits_value {
            // Layout rounds that room to whole device pixels.
            Some(_) => width - window.pixel_snap(CARET_WIDTH),
            None => width,
        }
    }

    /// The words that give a field that fits its value its width, the caret's room after them.
    fn width_from_value(
        &self,
        empty_width: Pixels,
        direction: TextDirection,
        window: &Window,
    ) -> gpui::Div {
        let text = self.display_text();
        let words = if text.is_empty() { self.placeholder(window) } else { text };
        let inset = ThemeSpace::COMPACT * 2.;
        direction
            .pad(gpui::div(), px(0.), CARET_WIDTH)
            .invisible()
            .min_w(if text.is_empty() { empty_width - inset } else { px(0.) })
            .overflow_hidden()
            .whitespace_nowrap()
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
        self.press = None;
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
            FieldChrome::Bare | FieldChrome::Search => self.text_height(),
            FieldChrome::Inset => self.text_height() + ThemeSpace::HAIRLINE * 2.,
        }
    }

    pub(super) fn line_height(&self) -> Pixels {
        self.style.line_height.expect("a field's text style has a line height")
    }

    fn text_height(&self) -> Pixels {
        let line = self.line_height();
        if self.kind() == InputKind::GroupedCode {
            line.max(px(60.))
        } else {
            line
        }
    }

    /// Whether the field breaks its text over lines at its edge.
    pub(super) fn wraps(&self) -> bool {
        self.kind() == InputKind::GroupedCode || self.chips.is_some()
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
        self.let_go_of_chip();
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
        self.select(Selection::new(0, self.display_text().len()), window, cx);
    }

    /// Where the caret can stop: between graphemes, at the end, and on both sides of a chip,
    /// which a combining character after it would otherwise join.
    fn caret_stops(&self) -> Vec<usize> {
        let text = self.display_text();
        let mut stops: Vec<usize> = text.grapheme_indices(true).map(|(byte, _)| byte).collect();
        stops.push(text.len());
        if self.chips.is_some() {
            for (byte, character) in text.char_indices() {
                if chips::chip_index(character).is_some() {
                    stops.extend([byte, byte + character.len_utf8()]);
                }
            }
            stops.sort_unstable();
            stops.dedup();
        }
        stops
    }

    fn adjacent(&self, offset: usize, right: bool) -> usize {
        let stops = self.caret_stops();
        if right {
            let next = stops.into_iter().find(|byte| *byte > offset);
            next.unwrap_or(self.display_text().len())
        } else {
            stops.into_iter().rev().find(|byte| *byte < offset).unwrap_or(0)
        }
    }

    /// The bytes and the letters of the row that shows `caret`. Until the field has drawn its
    /// newest text whole, all of the text is that row.
    fn row_order(&self, caret: Caret, cx: &App) -> (Range<usize>, Cow<'_, LetterOrder>) {
        let text = self.display_text();
        if let Some(layout) = &self.layout {
            if let Some((row, order)) = layout.row_order(text, caret) {
                return (row, Cow::Borrowed(order));
            }
        }
        let order = if self.chips.is_some() {
            LetterOrder::chip_line(text, 0, self.direction(cx))
        } else if self.kind() == InputKind::Secret {
            LetterOrder::dots(text, self.direction(cx))
        } else {
            LetterOrder::line(text, 0, TextDirection::of_line(text))
        };
        (0..text.len(), Cow::Owned(order))
    }

    /// Moves the caret, or the selection's moving end, the way the key points.
    fn move_cursor(&mut self, right: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let range = selection.range();
        let head = if extend || range.is_empty() {
            let (_, order) = self.row_order(selection.head, cx);
            order.beside(selection.head.offset, right).unwrap_or_else(|| {
                // Past the row's end comes the next caret stop, and past its start the one
                // before.
                self.adjacent(selection.head.offset, right != order.direction().is_rtl())
            })
        } else {
            let (row, order) = self.row_order(selection.caret_before(range.start), cx);
            let to_end = if self.row_order(selection.caret_before(range.end), cx).0 == row {
                (order.edge_of(range.end) > order.edge_of(range.start)) == right
            } else {
                right != order.direction().is_rtl()
            };
            if to_end {
                range.end
            } else {
                range.start
            }
        };
        let anchor = if extend { selection.anchor } else { head };
        self.select(Selection::new(anchor, head), window, cx);
    }

    fn move_vertical(&mut self, down: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if !self.wraps() {
            cx.propagate();
            return;
        }
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let layout = self.layout.as_ref().expect("a field takes keys after it has painted");
        let head = layout.vertical_neighbor(selection.head, down);
        let anchor = if extend { selection.anchor } else { head.offset };
        self.select(Selection { anchor, head }, window, cx);
    }

    /// Moves the caret to the start or the end of the line that shows it, or with `extend`
    /// selects to there.
    fn line_end(&mut self, end: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let layout = self.layout.as_ref().expect("a field takes keys after it has painted");
        let head = layout.line_end(selection.head, end);
        let anchor = if extend { selection.anchor } else { head.offset };
        self.select(Selection { anchor, head }, window, cx);
    }

    /// Moves the caret to the start or the end of the whole text, or with `extend` selects to
    /// there.
    fn text_end(&mut self, end: bool, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let head = if end { self.display_text().len() } else { 0 };
        let anchor = if extend { self.selection().anchor } else { head };
        self.select(Selection::new(anchor, head), window, cx);
    }

    fn delete(&mut self, right: bool, window: &Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let selection = self.selection();
        let mut range = selection.range();
        if range.is_empty() {
            let mut offset = self.adjacent(selection.head.offset, right);
            if self.kind() == InputKind::GroupedCode {
                let separator = if right { selection.head.offset } else { offset };
                if self.text().as_bytes().get(separator) == Some(&b' ') {
                    offset = self.adjacent(offset, right);
                }
            }
            range = offset.min(selection.head.offset)..offset.max(selection.head.offset);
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

    /// Whether the field has text selected that may leave it.
    fn copies(&self) -> bool {
        self.kind() != InputKind::Secret
            && !self.selection().range().is_empty()
            && self.marked().is_none()
    }

    fn copy(&mut self, cut: bool, window: &Window, cx: &mut Context<Self>) {
        // A key may arrive before the field has drawn without its copy handlers.
        if !self.copies() {
            return;
        }
        let range = self.selection().range();
        match &self.chips {
            Some(values) => {
                let item: ClipboardItem = chips::copied(&self.text()[range], values);
                cx.write_to_clipboard(item);
            }
            None => Pasteboard::copy(&self.text()[range], cx),
        }
        if cut {
            self.in_own_step(|editor| editor.delete(false, window, cx));
        }
    }

    /// Pastes the clipboard's words, or its chip in a field that knows the chip's value,
    /// unless the person asked for `plain` text.
    fn paste_from_clipboard(&mut self, plain: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        let Some(item) = cx.read_from_clipboard() else { return };
        self.in_own_step(|editor| match editor.chips.clone() {
            Some(values) if !plain => {
                if let Some(text) = chips::pasted(&item, &values) {
                    let edited = editor.buffer.replace(None, &text);
                    let event = edited.then_some(EditorEvent::Edited { inserted: true });
                    editor.changed(event, window, cx);
                }
            }
            _ => {
                if let Some(text) = item.text() {
                    editor.replace_text_in_range(None, &text, window, cx);
                }
            }
        });
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.marked().is_some() {
            return;
        }
        if self.submit {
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
        if event.click_count == 1 && !event.modifiers.shift {
            if let Some(at) = self.layout.as_ref().and_then(|layout| layout.chip_at(event.position))
            {
                let end = self.adjacent(at, true);
                self.select(Selection::new(at, end), window, cx);
                self.press = Some(Press::Chip { at, drop: None });
                return;
            }
        }
        self.press = Some(Press::Select);
        if event.click_count >= 3 {
            self.select_all(window, cx);
        } else {
            self.mouse_select(event.position, event.modifiers.shift, window, cx);
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !event.dragging() {
            return;
        }
        match &mut self.press {
            Some(Press::Chip { drop, .. }) => {
                let layout =
                    self.layout.as_ref().expect("a field takes the pointer after it has painted");
                let to = Some(layout.caret_at(event.position).offset);
                if *drop != to {
                    *drop = to;
                    cx.notify();
                }
            }
            Some(Press::Select) => self.mouse_select(event.position, true, window, cx),
            None => {}
        }
    }

    /// Ends a press: a dragged chip moves to where the pointer let it go.
    fn mouse_up(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(Press::Chip { at, drop: Some(drop) }) = self.press.take() {
            self.move_chip(at, drop, window, cx);
            cx.notify();
        }
    }

    /// Ends a press outside the field, which moves nothing.
    fn mouse_up_out(&mut self, cx: &mut Context<Self>) {
        if matches!(self.press.take(), Some(Press::Chip { drop: Some(_), .. })) {
            cx.notify();
        }
    }

    /// Moves the chip that starts at `at` to `to`, as one edit.
    fn move_chip(&mut self, at: usize, to: usize, window: &Window, cx: &mut Context<Self>) {
        let text = self.display_text();
        let end = self.adjacent(at, true);
        if (at..=end).contains(&to) {
            return;
        }
        let chip = &text[at..end];
        let (range, moved, caret) = if to < at {
            (to..end, format!("{chip}{}", &text[to..at]), to + chip.len())
        } else {
            (at..to, format!("{}{chip}", &text[end..to]), to)
        };
        let range = to_utf16(text, range);
        let edited = self.in_own_step(|editor| editor.buffer.replace(Some(range), &moved));
        let event = edited.then_some(EditorEvent::Edited { inserted: false });
        self.changed(event, window, cx);
        self.select(Selection::caret(caret), window, cx);
    }

    fn mouse_select(
        &mut self,
        point: Point<Pixels>,
        extend: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let layout = self.layout.as_ref().expect("a field takes the pointer after it has painted");
        let at = layout.caret_at(point);
        let offset = at.offset.min(self.display_text().len());
        let offset =
            self.caret_stops().into_iter().take_while(|stop| *stop <= offset).last().unwrap_or(0);
        let anchor = if extend { self.selection().anchor } else { offset };
        self.select(Selection { anchor, head: Caret { offset, ..at } }, window, cx);
    }
}

impl Focusable for TextEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<EditorEvent> for TextEditor {}
