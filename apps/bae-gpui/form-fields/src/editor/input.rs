//! What the system's input methods read and write of a field's editor.

use std::{borrow::Cow, ops::Range};

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};

use super::{EditorEvent, TextEditor};
use crate::{
    chips,
    text_buffer::{from_utf16, to_utf16, InputKind, Selection},
};

impl TextEditor {
    /// What the system typed, without the characters that stand for chips in a field with
    /// chips.
    fn typed<'a>(&self, text: &'a str) -> Cow<'a, str> {
        match self.chip_values() {
            Some(_) => Cow::Owned(chips::typed(text)),
            None => Cow::Borrowed(text),
        }
    }
}

impl EntityInputHandler for TextEditor {
    fn accepts_text_input(&self, window: &mut Window, _: &mut Context<Self>) -> bool {
        self.is_focused(window)
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        if self.kind() == InputKind::Secret {
            return None;
        }
        let text = self.display_text();
        let range = from_utf16(text, range);
        *adjusted = Some(to_utf16(text, range.clone()));
        Some(text[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let selection = self.selection();
        (self.enabled || ignore_disabled).then(|| UTF16Selection {
            range: to_utf16(self.display_text(), selection.range()),
            reversed: selection.head.offset < selection.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked().map(|range| to_utf16(self.display_text(), range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_focused(window) && self.marked().is_some() {
            let edited = self.buffer.accept_preedit();
            let event = edited.then_some(EditorEvent::Edited { inserted: true });
            self.changed(event, window, cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_focused(window) {
            let text = &self.typed(text);
            let edited = if range.is_none() && text.is_empty() && self.marked().is_some() {
                self.buffer.cancel();
                false
            } else {
                self.buffer.replace(range, text)
            };
            let event = edited.then_some(EditorEvent::Edited { inserted: !text.is_empty() });
            self.changed(event, window, cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_focused(window) {
            self.buffer.mark(range, &self.typed(text), selected);
            self.changed(None, window, cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        self.layout
            .as_ref()?
            .range_bounds(from_utf16(self.display_text(), range), self.selection())
            .into_iter()
            .next()
    }

    fn selection_bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.layout.as_ref().map_or_else(Vec::new, |layout| {
            layout.range_bounds(from_utf16(self.display_text(), range), self.selection())
        })
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let byte = self.layout.as_ref()?.caret_at(point).offset;
        self.display_text().get(..byte).map(|text| text.encode_utf16().count())
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = from_utf16(self.display_text(), range);
        self.select(Selection::new(range.start, range.end), window, cx);
    }
}
