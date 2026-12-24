import AppKit

extension NSView {
    /// Has `action` take the notification of each undo and redo, of any undo
    /// manager, while the view is in a window. A view calls this from
    /// `viewDidMoveToWindow`.
    public func observeUndoAndRedo(_ action: Selector) {
        for name in [
            Notification.Name.NSUndoManagerDidUndoChange,
            .NSUndoManagerDidRedoChange,
        ] {
            NotificationCenter.default.removeObserver(
                self,
                name: name,
                object: nil
            )
            if window != nil {
                NotificationCenter.default.addObserver(
                    self,
                    selector: action,
                    name: name,
                    object: nil
                )
            }
        }
    }
}

extension NSTextView {
    /// Posts a text change when `notification` is an undo or a redo of this
    /// view's undo manager: AppKit posts none for the text one changes.
    public func reportUndoOrRedo(_ notification: Notification) {
        if notification.object as? UndoManager === undoManager {
            didChangeText()
        }
    }
}
