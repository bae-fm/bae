//! The shared borders, backgrounds and labels for form fields.

mod autocomplete_text_field;
mod chip_lines;
mod chips;
mod editor;
mod editor_layout;
mod field_line;
mod letter_order;
mod pin_cells;
mod row_breaks;
mod text_buffer;
mod token;

pub use autocomplete_text_field::AutocompleteTextField;
pub use chips::{ChipValue, FieldPiece};
pub use editor::{EditorEvent, EditorOptions, TextEditor, EDITOR_CONTEXT};
pub use text_buffer::InputKind;
pub use token::GpuiToken;

/// The editor's actions that an *Edit* menu sends to the field that has the keys.
pub mod edit_actions {
    pub use crate::editor::{Copy, Cut, Delete, Paste, PastePlainText, Redo, SelectAll, Undo};
}

mod add_entry_label;
mod boxed_field;
mod field_chrome;

pub use add_entry_label::AddEntryLabel;
pub use boxed_field::BoxedField;
pub use field_chrome::FieldChrome;
