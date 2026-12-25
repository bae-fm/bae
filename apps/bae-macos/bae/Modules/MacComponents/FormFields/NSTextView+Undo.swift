import AppKit
import BaeKit
import BaeKitViews
import OSLog

private let logger = Logger.bae("TextViewEdits")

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

/// How a field that doesn't take each edit as typed rewrites one.
public struct TextRewrite {
    /// What the field does with an edit that puts `replacement` in `range` of
    /// `text`: the text it takes and where the caret goes, a UTF-16 offset,
    /// or nil when it takes nothing of the edit. A rewrite leaves its own
    /// text as it is.
    let kept:
        @MainActor (
            _ text: String, _ range: NSRange, _ replacement: String
        ) -> (text: String, caret: Int)?
    /// Takes the report when the view refuses the rewritten text.
    let bugReporter: (any BridgeBugReporter)?
    /// Shows the person that bug, which loses their edit.
    let onBug: @MainActor (BridgeError) -> Void

    /// The rewrite of a field that reads each edit as the text it would
    /// leave, with the caret at `caret`, a UTF-16 offset.
    public init(
        reportingTo bugReporter: (any BridgeBugReporter)?,
        onBug: @escaping @MainActor (BridgeError) -> Void,
        kept:
            @escaping @MainActor (String, Int) -> (text: String, caret: Int)
    ) {
        self.kept = { text, range, replacement in
            kept(
                (text as NSString)
                    .replacingCharacters(in: range, with: replacement),
                range.location + replacement.utf16.count
            )
        }
        self.bugReporter = bugReporter
        self.onBug = onBug
    }

    /// The rewrite of a field that takes at most `limit` ASCII digits. An
    /// edit puts in those of its digits that fit beside the ones it leaves,
    /// so it drops no digit outside its range. An edit with no digit that
    /// fits changes nothing.
    public init(
        takingDigits limit: Int,
        reportingTo bugReporter: (any BridgeBugReporter)?,
        onBug: @escaping @MainActor (BridgeError) -> Void
    ) {
        kept = { text, range, replacement in
            let left = (text as NSString).length - range.length
            // The caller can set a text longer than the limit, which leaves
            // no room.
            let digits = replacement.asciiDigits(upTo: max(limit - left, 0))
            guard !digits.isEmpty || replacement.isEmpty else { return nil }
            return (
                (text as NSString)
                    .replacingCharacters(in: range, with: digits),
                range.location + digits.utf16.count
            )
        }
        self.bugReporter = bugReporter
        self.onBug = onBug
    }
}

extension NSTextView {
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
        guard let kept = rewrite.kept(string, range, replacement) else {
            return false
        }
        let typed = (string as NSString)
            .replacingCharacters(in: range, with: replacement)
        guard kept.text != typed else { return true }
        if kept.text != string {
            do throws(BridgeError) {
                try replaceText(
                    with: kept.text,
                    reportingTo: rewrite.bugReporter
                )
            }
            catch {
                rewrite.onBug(error)
                return false
            }
        }
        setSelectedRange(NSRange(location: kept.caret, length: 0))
        return false
    }

    /// Replaces the text as an edit that Undo takes back, whose change the
    /// view posts. Setting `string`, or a field's `stringValue`, records no
    /// edit, so Undo's earlier edits would change the wrong characters.
    ///
    /// The view refusing the edit is a bug, which goes to `bugReporter`. The
    /// text then stays as it was, and the call throws the bug, which the
    /// caller shows the person.
    public func replaceText(
        with text: String,
        reportingTo bugReporter: (any BridgeBugReporter)?
    ) throws(BridgeError) {
        breakUndoCoalescing()
        let whole = NSRange(location: 0, length: (string as NSString).length)
        guard shouldChangeText(in: whole, replacementString: text) else {
            // The text isn't logged: it can be a password.
            throw logger.reportBug(
                operation: "replace a field's text",
                detail: "the text view refused it, editable: \(isEditable)",
                to: bugReporter
            )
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
