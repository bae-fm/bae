import AppKit
import BaeKit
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
    /// What the field keeps of an edit that would leave `text` with the caret
    /// at `caret`, a UTF-16 offset: the text, and where the caret goes. A
    /// rewrite leaves its own text as it is.
    let kept:
        @MainActor (_ text: String, _ caret: Int) -> (text: String, caret: Int)
    /// Takes the report when the view refuses the rewritten text.
    let bugReporter: (any BridgeBugReporter)?
    /// Shows the person that bug, which loses their edit.
    let onBug: @MainActor (BridgeError) -> Void

    public init(
        reportingTo bugReporter: (any BridgeBugReporter)?,
        onBug: @escaping @MainActor (BridgeError) -> Void,
        kept:
            @escaping @MainActor (String, Int) -> (text: String, caret: Int)
    ) {
        self.kept = kept
        self.bugReporter = bugReporter
        self.onBug = onBug
    }

    /// The rewrite of a field that keeps only some characters, which leaves
    /// the caret after the ones it kept before it.
    public init(
        keeping filter: @escaping @MainActor (String) -> String,
        reportingTo bugReporter: (any BridgeBugReporter)?,
        onBug: @escaping @MainActor (BridgeError) -> Void
    ) {
        self.init(reportingTo: bugReporter, onBug: onBug) { text, caret in
            (
                filter(text),
                filter((text as NSString).substring(to: caret)).utf16.count
            )
        }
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
        let typed = (string as NSString)
            .replacingCharacters(in: range, with: replacement)
        let kept = rewrite.kept(
            typed,
            range.location + replacement.utf16.count
        )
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
