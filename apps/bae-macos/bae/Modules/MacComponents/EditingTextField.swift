import AppKit

/// A text field that knows whether the person is typing in it: whether its
/// field editor is the window's first responder.
@MainActor
protocol EditingField: NSTextField {}

extension EditingField {
    /// Whether the field's editor is the window's first responder.
    var isEditing: Bool {
        guard let editor = currentEditor() else { return false }
        return window?.firstResponder === editor
    }
}

/// A text field that says when it gains and loses its field editor, which is
/// what "focused" is for a field a person types into.
///
/// A secure field (`NSSecureTextField`) says the same with overrides of its
/// own: its class is AppKit's, and Swift adds overrides to a class only
/// through a subclass of it.
open class EditingTextField: FocusingTextField, EditingField {
    /// Called with `true` when the field takes its editor and `false` when
    /// the editing ends.
    public var onEditingChange: ((Bool) -> Void)?

    public override func becomeFirstResponder() -> Bool {
        let became = super.becomeFirstResponder()
        if became { onEditingChange?(true) }
        return became
    }

    public override func textDidEndEditing(_ notification: Notification) {
        super.textDidEndEditing(notification)
        onEditingChange?(false)
    }

    /// Listens for undo and redo while the field is in a window.
    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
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
                    selector: #selector(undoneOrRedone(_:)),
                    name: name,
                    object: nil
                )
            }
        }
    }

    /// AppKit posts no text change when an undo or a redo changes the field
    /// editor's text, so the field posts one, and its delegate reads the text
    /// that the field shows.
    @objc
    private func undoneOrRedone(_ notification: Notification) {
        if let editor = currentEditor() as? NSTextView,
            notification.object as? UndoManager === editor.undoManager
        {
            editor.didChangeText()
        }
    }
}

/// Keeps AppKit from dimming the text when SwiftUI propagates a disabled
/// environment. The caller disables focus and dims the text and chrome together.
open class UndimmedTextField: EditingTextField {
    public override var isEnabled: Bool {
        didSet {
            if !isEnabled { isEnabled = true }
        }
    }
}
