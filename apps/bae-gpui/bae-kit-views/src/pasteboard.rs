use gpui::{App, ClipboardItem};

/// The system clipboard for copy actions in shared views and screens.
pub struct Pasteboard;

impl Pasteboard {
    /// Copy plain text during the input action that requested it.
    pub fn copy(text: &str, cx: &mut App) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    }
}
