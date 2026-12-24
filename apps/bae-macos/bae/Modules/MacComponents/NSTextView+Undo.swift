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

/// What a field that doesn't take each edit as typed keeps of one that would
/// leave `text` with the caret at `caret`, a UTF-16 offset: the text, and
/// where the caret goes. A rewrite leaves its own text as it is.
public typealias TextRewrite =
    @MainActor (_ text: String, _ caret: Int) -> (text: String, caret: Int)

extension NSTextView {
    /// The rewrite of a field that keeps only some characters, which leaves
    /// the caret after the ones it kept before it.
    public static func rewrite(
        keeping filter: @escaping @MainActor (String) -> String
    ) -> TextRewrite {
        { text, caret in
            (
                filter(text),
                filter((text as NSString).substring(to: caret)).utf16.count
            )
        }
    }

    /// The answer to `textView(_:shouldChangeTextIn:replacementString:)` of a
    /// field with a `rewrite`: whether the edit goes ahead as typed. When the
    /// rewrite changes what the edit would leave, the view takes the rewritten
    /// text instead, as one edit. Each text that Undo goes back to is then one
    /// the field showed.
    func takesAsTyped(
        _ replacement: String,
        in range: NSRange,
        rewrittenBy rewrite: TextRewrite
    ) -> Bool {
        let typed = (string as NSString)
            .replacingCharacters(in: range, with: replacement)
        let kept = rewrite(typed, range.location + replacement.utf16.count)
        guard kept.text != typed else { return true }
        if kept.text != string { replaceText(with: kept.text) }
        setSelectedRange(NSRange(location: kept.caret, length: 0))
        return false
    }

    /// Replaces the text as an edit that Undo takes back, whose change the
    /// view posts. Setting `string`, or a field's `stringValue`, records no
    /// edit, so Undo's earlier edits would change the wrong characters.
    public func replaceText(with text: String) {
        breakUndoCoalescing()
        let whole = NSRange(location: 0, length: (string as NSString).length)
        guard shouldChangeText(in: whole, replacementString: text) else {
            return
        }
        replaceCharacters(in: whole, with: text)
        didChangeText()
    }

    /// Posts a text change when `notification` is an undo or a redo of this
    /// view's undo manager: AppKit posts none for the text one changes.
    public func reportUndoOrRedo(_ notification: Notification) {
        if notification.object as? UndoManager === undoManager {
            didChangeText()
        }
    }
}
