//! The keys a field's editor takes.

use gpui::{actions, App, Global, KeyBinding};

actions!(
    field_editor,
    [
        Up,
        Down,
        ExtendUp,
        ExtendDown,
        Left,
        Right,
        ExtendLeft,
        ExtendRight,
        Home,
        End,
        ExtendHome,
        ExtendEnd,
        TextStart,
        TextEnd,
        ExtendTextStart,
        ExtendTextEnd,
        SelectAll,
        Backspace,
        Delete,
        Cut,
        Copy,
        Paste,
        PastePlainText,
        Undo,
        Redo,
        Submit,
        Escape
    ]
);

/// The key context of a field's editor, which a window's shortcut names to
/// leave the keys of a focused field to it.
pub const EDITOR_CONTEXT: &str = "BaeTextEditor";

struct BoundEditorKeys;
impl Global for BoundEditorKeys {}

pub(super) fn bind_keys(cx: &mut App) {
    if cx.has_global::<BoundEditorKeys>() {
        return;
    }
    cx.set_global(BoundEditorKeys);
    let context = Some(EDITOR_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("shift-up", ExtendUp, context),
        KeyBinding::new("shift-down", ExtendDown, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("shift-left", ExtendLeft, context),
        KeyBinding::new("shift-right", ExtendRight, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("shift-home", ExtendHome, context),
        KeyBinding::new("shift-end", ExtendEnd, context),
        KeyBinding::new("ctrl-home", TextStart, context),
        KeyBinding::new("ctrl-end", TextEnd, context),
        KeyBinding::new("ctrl-shift-home", ExtendTextStart, context),
        KeyBinding::new("ctrl-shift-end", ExtendTextEnd, context),
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("enter", Submit, context),
        KeyBinding::new("escape", Escape, context),
    ]);
    #[cfg(target_os = "macos")]
    let [select_all, cut, copy, paste, plain, undo, redo] =
        ["cmd-a", "cmd-x", "cmd-c", "cmd-v", "cmd-shift-v", "cmd-z", "cmd-shift-z"];
    #[cfg(not(target_os = "macos"))]
    let [select_all, cut, copy, paste, plain, undo, redo] =
        ["ctrl-a", "ctrl-x", "ctrl-c", "ctrl-v", "ctrl-shift-v", "ctrl-z", "ctrl-shift-z"];
    cx.bind_keys([
        KeyBinding::new(select_all, SelectAll, context),
        KeyBinding::new(cut, Cut, context),
        KeyBinding::new(copy, Copy, context),
        KeyBinding::new(paste, Paste, context),
        KeyBinding::new(plain, PastePlainText, context),
        KeyBinding::new(undo, Undo, context),
        KeyBinding::new(redo, Redo, context),
    ]);
    // Windows and Linux redo with Ctrl+Y as well.
    #[cfg(not(target_os = "macos"))]
    cx.bind_keys([KeyBinding::new("ctrl-y", Redo, context)]);
}
