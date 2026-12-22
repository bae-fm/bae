//! The shared borders, backgrounds and labels for form fields.

mod editor;
mod editor_layout;
mod pin_cells;
mod text_buffer;

pub use editor::{EditorEvent, EditorOptions, TextEditor};
pub use text_buffer::InputKind;

mod add_entry_label;
mod boxed_field;
mod field_chrome;

pub use add_entry_label::AddEntryLabel;
pub use boxed_field::BoxedField;
pub use field_chrome::FieldChrome;
