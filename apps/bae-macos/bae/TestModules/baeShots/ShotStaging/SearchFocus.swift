import AppKit
import BaeKit
import Combine
import SwiftUI

/// The requests that the search field take the keyboard focus, as the
/// window's Search menu item sends them.
@MainActor
final class SearchFocus {
    let requests = PassthroughSubject<Void, Never>()

    /// Whether a field of `host` is first responder in its window. When none
    /// is, the first editable field, the search field, is made first
    /// responder: SwiftUI does not move AppKit's focus in a window of an app
    /// that is not active, and takes the focus from AppKit once it moves.
    func fieldHasKeyboard(in host: NSView) -> Bool {
        guard let window = host.window else { return false }
        let fields = Self.textFields(in: host).filter(\.isEditable)
        if !(window.firstResponder is NSText), let field = fields.first {
            window.makeFirstResponder(field)
            // Focusing selects the typed text; a person who just typed has
            // the caret after it, as the boards draw.
            if let editor = field.currentEditor() {
                editor.selectedRange = NSRange(
                    location: editor.string.utf16.count,
                    length: 0
                )
            }
        }
        return window.firstResponder is NSText
    }

    /// Types `text` into the search field of `host` as a person would, once
    /// the field has the keyboard; false until it has.
    func types(_ text: String, in host: NSView) -> Bool {
        guard fieldHasKeyboard(in: host),
            let editor = host.window?.firstResponder as? NSTextView
        else { return false }
        if editor.string != text {
            editor.insertText(
                text,
                replacementRange: NSRange(
                    location: 0,
                    length: editor.string.utf16.count
                )
            )
        }
        return true
    }

    private static func textFields(in view: NSView) -> [NSTextField] {
        view.subviews.flatMap { subview in
            (subview as? NSTextField).map { [$0] } ?? []
                + textFields(in: subview)
        }
    }
}
