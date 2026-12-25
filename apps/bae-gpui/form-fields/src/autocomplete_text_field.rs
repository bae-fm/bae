//! A text field that completes the typed prefix with a suggestion.

use std::ops::Range;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use gpui::{Context, Entity, EventEmitter, Subscription, Window};
use unicode_segmentation::UnicodeSegmentation;

use crate::{BoxedField, EditorEvent, EditorOptions, TextEditor};

/// A boxed field whose typed prefix the first suggestion that starts with it completes, with the
/// part the completion added selected. Deleting completes nothing until the person types forward
/// again. The field's events are its editor's, sent after the completion.
pub struct AutocompleteTextField {
    editor: Entity<TextEditor>,
    strings: Entity<Strings>,
    suggestions: Vec<String>,
    /// What the person typed, without the part a completion added.
    typed: String,
    _editor: Subscription,
}

impl EventEmitter<EditorEvent> for AutocompleteTextField {}

impl AutocompleteTextField {
    pub fn new(
        options: EditorOptions,
        value: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = BoxedField::editor(options, value.clone(), strings.clone(), theme, window, cx);
        editor.update(cx, |editor, _| editor.set_submit_handler());
        let events = cx.subscribe_in(&editor, window, |field, _, event, window, cx| {
            if let EditorEvent::Edited { inserted } = event {
                field.follow_edit(*inserted, window, cx);
            }
            cx.emit(*event);
        });
        Self { editor, strings, suggestions: Vec::new(), typed: value, _editor: events }
    }

    /// The editor that draws the field and takes the keyboard.
    pub fn editor(&self) -> &Entity<TextEditor> {
        &self.editor
    }

    /// Show `value`, which did not come from the person, so that it is completed no further.
    pub fn set_text(&mut self, value: String, window: &Window, cx: &mut Context<Self>) {
        if self.editor.read(cx).text() != value {
            self.typed = value.clone();
            self.editor.update(cx, |editor, cx| editor.set_text(value, window, cx));
        }
    }

    /// What later typing completes from. The text the field shows stays.
    pub fn set_suggestions(&mut self, suggestions: Vec<String>) {
        self.suggestions = suggestions;
    }

    /// The part of `completion` past the `typed` prefix, in UTF-16 units. A completion that is
    /// shorter in UTF-16 than what was typed selects nothing and leaves the caret at its end.
    pub fn completion_selection_range(typed: &str, completion: &str) -> Range<usize> {
        let end = completion.encode_utf16().count();
        let start = typed.encode_utf16().count();
        if start <= end {
            start..end
        } else {
            end..end
        }
    }

    /// Keep what the person typed, and complete it when they `inserted` text past it.
    fn follow_edit(&mut self, inserted: bool, window: &Window, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).text().to_owned();
        let strings = self.strings.read(cx);
        let length = text.graphemes(true).count();
        let extended = inserted
            && length > self.typed.graphemes(true).count()
            && strings.has_prefix_ignoring_case(&text, &self.typed);
        self.typed.clone_from(&text);
        if !extended {
            return;
        }
        let completion = self.suggestions.iter().find(|suggestion| {
            suggestion.graphemes(true).count() > length
                && strings.has_prefix_ignoring_case(suggestion, &text)
        });
        let Some(completion) = completion else { return };
        let selected = Self::completion_selection_range(&text, completion);
        self.editor.update(cx, |editor, cx| editor.complete(completion, selected, window, cx));
    }
}
