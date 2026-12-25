use std::ops::Range;

use bae_gpui_bae_kit::bridge_code_editor_text;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputKind {
    Text,
    Secret,
    Digits(usize),
    GroupedCode,
}

/// Which line shows a caret where a line wraps onto the next, as the two lines meet at one
/// offset of the text.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum Affinity {
    /// The end of the upper line.
    Upstream,
    /// The start of the lower line.
    #[default]
    Downstream,
}

/// A place of the caret: before the byte at `offset`, on the line that `affinity` picks.
#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) struct Caret {
    pub offset: usize,
    pub affinity: Affinity,
}

impl Caret {
    pub(super) fn downstream(offset: usize) -> Self {
        Self { offset, affinity: Affinity::Downstream }
    }
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) struct Selection {
    pub anchor: usize,
    /// The end that moves, where the field draws its caret.
    pub head: Caret,
}

impl Selection {
    /// From `anchor` to `head`, downstream.
    pub(super) fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head: Caret::downstream(head) }
    }

    pub(super) fn caret(offset: usize) -> Self {
        Self::new(offset, offset)
    }

    pub(super) fn range(self) -> Range<usize> {
        self.anchor.min(self.head.offset)..self.anchor.max(self.head.offset)
    }

    /// The caret before the byte at `offset`: the head where the head is there.
    pub(super) fn caret_before(self, offset: usize) -> Caret {
        if offset == self.head.offset {
            self.head
        } else {
            Caret::downstream(offset)
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
pub(super) struct Draft {
    pub text: String,
    pub selection: Selection,
}

struct Preedit {
    draft: Draft,
    marked: Range<usize>,
}

/// Edits of one kind made one after another, which one step of Undo takes back.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Run {
    Typing,
    Deleting,
}

pub(super) struct TextBuffer {
    kind: InputKind,
    accepted: Draft,
    preedit: Option<Preedit>,
    undo: Vec<Draft>,
    redo: Vec<Draft>,
    /// The run that the next edit of its kind joins, in place of adding a step.
    run: Option<Run>,
}

impl TextBuffer {
    pub(super) fn new(kind: InputKind, text: String) -> Self {
        let mut buffer = Self {
            kind,
            accepted: Draft { text: String::new(), selection: Selection::default() },
            preedit: None,
            undo: Vec::new(),
            redo: Vec::new(),
            run: None,
        };
        buffer.set_text(text);
        buffer
    }

    pub(super) fn kind(&self) -> InputKind {
        self.kind
    }

    pub(super) fn accepted(&self) -> &Draft {
        &self.accepted
    }

    pub(super) fn visible(&self) -> &Draft {
        self.preedit.as_ref().map_or(&self.accepted, |preedit| &preedit.draft)
    }

    pub(super) fn marked(&self) -> Option<Range<usize>> {
        self.preedit.as_ref().map(|preedit| preedit.marked.clone())
    }

    pub(super) fn set_text(&mut self, text: String) {
        let (text, cursor) = self.normalized(&text, text.len());
        self.accepted = Draft { text, selection: Selection::caret(cursor) };
        self.preedit = None;
        self.undo.clear();
        self.redo.clear();
        self.end_run();
    }

    /// Has the next edit start a step of Undo of its own.
    pub(super) fn end_run(&mut self) {
        self.run = None;
    }

    /// Moves the caret or the selection for the person, which ends the run of edits.
    pub(super) fn select(&mut self, selection: Selection) {
        self.end_run();
        match &mut self.preedit {
            Some(preedit) => preedit.draft.selection = selection,
            None => self.accepted.selection = selection,
        }
    }

    pub(super) fn cancel(&mut self) -> bool {
        self.preedit.take().is_some()
    }

    pub(super) fn accept_preedit(&mut self) -> bool {
        let Some(Preedit { draft, .. }) = self.preedit.take() else {
            return false;
        };
        self.accept(&draft.text, draft.selection.head.offset, Run::Typing)
    }

    pub(super) fn replace(&mut self, range: Option<Range<usize>>, text: &str) -> bool {
        let run = if text.is_empty() { Run::Deleting } else { Run::Typing };
        let range = self.replacement_range(range);
        let mut next = self.visible().text.clone();
        let insert;
        let text = if let InputKind::Digits(limit) = self.kind {
            let kept = next.len() - range.len();
            insert = text
                .chars()
                .filter(char::is_ascii_digit)
                .take(limit.saturating_sub(kept))
                .collect::<String>();
            if !text.is_empty() && insert.is_empty() {
                self.cancel();
                return false;
            }
            &insert
        } else {
            text
        };
        let caret = range.start + text.len();
        next.replace_range(range, text);
        self.preedit = None;
        self.accept(&next, caret, run)
    }

    /// Puts `completion` in place of the text, with `selected` selected in UTF-16 units, as part
    /// of the step of Undo of the edit that it completes.
    pub(super) fn complete(&mut self, completion: &str, selected: Range<usize>) {
        let (text, _) = self.normalized(completion, completion.len());
        let selected = from_utf16(&text, selected);
        let selection = Selection::new(selected.start, selected.end);
        self.accepted = Draft { text, selection };
        self.preedit = None;
    }

    pub(super) fn mark(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
    ) {
        if text.is_empty() {
            self.cancel();
            return;
        }
        let range = self.replacement_range(range);
        let mut draft = self.visible().clone();
        let start = range.start;
        // A field is one paragraph, and an input method can compose a line break. A space for
        // each of its characters keeps the offsets by which the input method counts its text.
        let text = text.replace(['\r', '\n'], " ");
        draft.text.replace_range(range, &text);
        let end = start + text.len();
        let selection = selection.map_or(text.len()..text.len(), |r| from_utf16(&text, r));
        draft.selection = Selection::new(start + selection.start, start + selection.end);
        self.preedit = Some(Preedit { draft, marked: start..end });
    }

    pub(super) fn undo(&mut self) -> bool {
        self.restore_history(false)
    }

    pub(super) fn redo(&mut self) -> bool {
        self.restore_history(true)
    }

    fn restore_history(&mut self, redo: bool) -> bool {
        let (from, to) =
            if redo { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        let Some(draft) = from.pop() else {
            return false;
        };
        to.push(std::mem::replace(&mut self.accepted, draft));
        self.end_run();
        true
    }

    fn replacement_range(&self, range: Option<Range<usize>>) -> Range<usize> {
        range
            .map(|range| from_utf16(&self.visible().text, range))
            .or_else(|| self.marked())
            .unwrap_or_else(|| self.visible().selection.range())
    }

    fn accept(&mut self, text: &str, cursor: usize, run: Run) -> bool {
        let (text, cursor) = self.normalized(text, cursor);
        let selection = Selection::caret(cursor);
        if text == self.accepted.text {
            self.accepted.selection = selection;
            return false;
        }
        let previous = std::mem::replace(&mut self.accepted, Draft { text, selection });
        // Avoid retaining previous passwords in the edit history.
        if self.kind != InputKind::Secret && self.run != Some(run) {
            self.undo.push(previous);
        }
        self.run = Some(run);
        self.redo.clear();
        true
    }

    /// The text the field stores for `text`, and where the byte offset `cursor` falls in it.
    fn normalized(&self, text: &str, cursor: usize) -> (String, usize) {
        let mut digits = 0;
        match self.kind {
            // Core groups a code, as the form that takes the field's text does.
            InputKind::GroupedCode => {
                let grouped = bridge_code_editor_text(text.to_owned());
                let cursor = to_utf16(text, 0..cursor).end;
                let cursor = grouped.original_to_display[cursor] as usize;
                let cursor = from_utf16(&grouped.text, cursor..cursor).start;
                (grouped.text, cursor)
            }
            InputKind::Digits(limit) => rewritten(text, cursor, |grapheme| {
                let kept = digits < limit && grapheme.bytes().all(|byte| byte.is_ascii_digit());
                digits += usize::from(kept);
                kept.then_some(grapheme)
            }),
            InputKind::Text | InputKind::Secret => rewritten(text, cursor, |grapheme| {
                Some(if matches!(grapheme, "\r" | "\n" | "\r\n") { " " } else { grapheme })
            }),
        }
    }
}

/// `text` with what `keep` answers for each grapheme in its place, and where the byte offset
/// `cursor` falls in the result.
fn rewritten<'a>(
    text: &'a str,
    cursor: usize,
    mut keep: impl FnMut(&'a str) -> Option<&'a str>,
) -> (String, usize) {
    let mut output = String::new();
    let mut cursor_in_output = 0;
    for (offset, grapheme) in text.grapheme_indices(true) {
        let Some(kept) = keep(grapheme) else { continue };
        output.push_str(kept);
        if offset < cursor {
            cursor_in_output = output.len();
        }
    }
    (output, cursor_in_output)
}

pub(super) fn from_utf16(text: &str, range: Range<usize>) -> Range<usize> {
    let start = byte_offset(text, range.start, false);
    let end = if range.is_empty() { start } else { byte_offset(text, range.end, true) };
    start..end.max(start)
}

fn byte_offset(text: &str, offset: usize, round_up: bool) -> usize {
    let mut units = 0;
    for (byte, character) in text.char_indices() {
        let end = units + character.len_utf16();
        if offset < end {
            return if round_up && offset > units { byte + character.len_utf8() } else { byte };
        }
        units = end;
    }
    text.len()
}

pub(super) fn to_utf16(text: &str, range: Range<usize>) -> Range<usize> {
    let start = text[..range.start].encode_utf16().count();
    let length = text[range].encode_utf16().count();
    start..start + length
}

#[cfg(test)]
#[path = "text_buffer_tests.rs"]
mod tests;
