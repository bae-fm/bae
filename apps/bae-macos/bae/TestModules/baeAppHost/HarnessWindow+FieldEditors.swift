import AppKit
import Testing

@testable import baeTestSupport

/// The field editor that SwiftUI's text fields share. AppKit gives each of
/// them the same editor, which outlives the window it edited in, and the
/// editor keeps the views it laid out for its last text. The first field
/// that edits with it in the next window removes those views as it lays
/// out, which lays out the whole window once more: a count after a test
/// that typed would then differ from a count after one that did not.
extension HarnessWindow {
    /// The field editors the window's text fields edit with. Read them before
    /// the window's views go.
    func textFieldEditors() -> [NSTextView] {
        guard let content = window.contentView else {
            Issue.record(
                "the closing window has no content view, so its text fields' editors keep their text"
            )
            return []
        }
        var editors: [NSTextView] = []
        for case let field as NSTextField in SnapshotTestSupport.descendants(
            of: content
        ) {
            guard let editor = field.cell?.fieldEditor(for: field),
                !editors.contains(where: { $0 === editor })
            else { continue }
            editors.append(editor)
        }
        return editors
    }

    /// Empties each of `editors` and lays out its text, so that it keeps no
    /// view of the text a closed window showed, as at the app's launch.
    /// Setting the text from code tells no field of the change.
    static func empty(_ editors: [NSTextView]) {
        for editor in editors {
            editor.string = ""
            editor.textLayoutManager?.textViewportLayoutController
                .layoutViewport()
        }
    }
}
