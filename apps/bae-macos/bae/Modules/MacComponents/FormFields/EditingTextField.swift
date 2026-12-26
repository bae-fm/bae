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

extension NSTextContentType {
    /// Text of a kind that macOS's AutoFill stores none of, such as a folder's
    /// name.
    ///
    /// AppKit guesses what a field with no content type takes from the words
    /// around it. It takes "Folder name" for a contact's name, and opens
    /// AutoFill's list over what is under the field. It makes no guess at a
    /// field that has a type. AppKit documents neither this nor a setting that
    /// turns the guess off, and the types it declares name what a field can be
    /// filled with, so this type is bae's own.
    static let notInAutoFill = NSTextContentType(
        rawValue: "fm.bae.not-in-autofill"
    )
}

/// A text field that says when it gains and loses its field editor, which is
/// what "focused" is for a field a person types into. AutoFill offers nothing
/// for it until its `contentType` names something AutoFill stores.
///
/// A secure field (`NSSecureTextField`) says the same with overrides of its
/// own: its class is AppKit's, and Swift adds overrides to a class only
/// through a subclass of it.
open class EditingTextField: FocusingTextField, EditingField,
    NSTextViewDelegate
{
    /// Called with `true` when the field takes its editor and `false` when
    /// the editing ends.
    public var onEditingChange: ((Bool) -> Void)?
    /// What the field keeps of each edit, for a field that doesn't take them
    /// as typed.
    public var rewrite: TextRewrite?

    public override init(frame: NSRect) {
        super.init(frame: frame)
        contentType = .notInAutoFill
    }

    @available(*, unavailable)
    public required init?(coder: NSCoder) { fatalError("not from a nib") }

    /// The field is its field editor's delegate, which the editor asks before
    /// an edit; it doesn't ask before an undo or a redo.
    open func textView(
        _ editor: NSTextView,
        shouldChangeTextIn range: NSRange,
        replacementString: String?
    ) -> Bool {
        // A change of attributes alone has no replacement.
        guard let rewrite, let replacementString else { return true }
        return editor.takesAsTyped(
            replacementString,
            in: range,
            rewrittenBy: rewrite
        )
    }

    public override func becomeFirstResponder() -> Bool {
        let became = super.becomeFirstResponder()
        if became { onEditingChange?(true) }
        return became
    }

    public override func textDidEndEditing(_ notification: Notification) {
        super.textDidEndEditing(notification)
        onEditingChange?(false)
    }

    public override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        observeUndoAndRedo(#selector(undoneOrRedone(_:)))
    }

    @objc
    private func undoneOrRedone(_ notification: Notification) {
        (currentEditor() as? NSTextView)?.reportUndoOrRedo(notification)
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
