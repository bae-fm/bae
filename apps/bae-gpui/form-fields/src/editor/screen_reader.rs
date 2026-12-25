//! What a field's editor does with the requests of a screen reader, a braille display or voice
//! control.

use bae_gpui_bae_kit::diagnostics::{debug_selection_skipped, warn_field_request};
use gpui::{accesskit::ActionData, Context, Window};

use super::{EditorEvent, TextEditor};
use crate::{chips, editor_layout::ReadOutRuns, text_buffer::to_utf16};

impl TextEditor {
    /// Moves the caret or selects the range that `data` names in `runs`, the runs of the frame
    /// that took the request.
    pub(super) fn screen_reader_selects(
        &mut self,
        runs: Option<&ReadOutRuns>,
        data: Option<&ActionData>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ActionData::SetTextSelection(asked)) = data else {
            warn_field_request(&self.options.id, data);
            return;
        };
        // The keys move no caret while an input method composes text.
        if self.marked().is_some() {
            debug_selection_skipped(&self.options.id, "an input method is composing text");
            return;
        }
        let selection = runs.and_then(|runs| runs.selection(asked, self.display_text()));
        let Some(selection) = selection else {
            debug_selection_skipped(&self.options.id, "the field's text has no such range");
            return;
        };
        self.focus.focus(window, cx);
        self.select(selection, window, cx);
    }

    /// Takes the value that `data` gives as an edit the person made, which one Undo takes back.
    pub(super) fn screen_reader_sets_value(
        &mut self,
        data: Option<&ActionData>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ActionData::Value(value)) = data else {
            warn_field_request(&self.options.id, data);
            return;
        };
        self.focus.focus(window, cx);
        self.cancel_preedit(window, cx);
        if self.read_out(self.text()) == value.as_ref() {
            return;
        }
        let text = match &self.chips {
            Some(values) => chips::replaced(self.text(), value, values),
            None => value.to_string(),
        };
        let all = to_utf16(self.text(), 0..self.text().len());
        let edited = self.in_own_step(|editor| editor.buffer.replace(Some(all), &text));
        let event = edited.then_some(EditorEvent::Edited { inserted: false });
        self.changed(event, window, cx);
    }
}
