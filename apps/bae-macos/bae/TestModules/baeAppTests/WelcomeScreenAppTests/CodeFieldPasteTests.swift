import AppKit
import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import WelcomeScreen
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Spec, §5.6: the code field shows a pasted code in groups of four.
@MainActor
@Suite("The code field's paste")
struct CodeFieldPasteTests {
    @Test
    func groupedPasteKeepsTheCaretWithTheInsertedCharacters() async throws {
        try await Self.withField(holding: "ABCD 1234") { field in
            // "CD ", which the paste replaces.
            field.editor.setSelectedRange(NSRange(location: 2, length: 3))
            try await field.paste(" xyz\n")

            #expect(field.editor.string == "ABxy z123 4")
            // After the "z".
            #expect(
                field.editor.selectedRange()
                    == NSRange(location: 6, length: 0)
            )
            #expect(field.form.codeInput == "ABxy z123 4")

            try await field.undo()
            #expect(field.editor.string == "ABCD 1234")
            #expect(field.form.codeInput == "ABCD 1234")
        }
    }

    @Test
    func clipboardPreservesOneTokenGroupedPasteAndUndo() async throws {
        try await Self.withField(holding: "") { field in
            try await field.paste("ABCD\r\n1234 xyz")

            #expect(field.editor.string == "ABCD 1234 xyz")
            #expect(field.form.codeInput == "ABCD 1234 xyz")

            try await field.undo()
            #expect(field.editor.string == "")
            #expect(field.form.codeInput == "")
        }
    }

    /// The code field in a window, with the keyboard.
    @MainActor
    private struct Field {
        let form: BootstrapCodeForm
        let editor: NSTextView
        let window: NSWindow
        let host: NSView

        /// Pastes `text` as Paste does, from a pasteboard of the test's own.
        func paste(_ text: String) async throws {
            let pasteboard = NSPasteboard.withUniqueName()
            defer { pasteboard.releaseGlobally() }
            pasteboard.setString(text, forType: .string)
            #expect(editor.readSelection(from: pasteboard, type: .string))
            try await SnapshotTestSupport.settle(host)
        }

        func undo() async throws {
            try HostedInput.undo(in: window)
            try await SnapshotTestSupport.settle(host)
        }
    }

    private static func withField(
        holding code: String,
        _ body: (Field) async throws -> Void
    ) async throws {
        let form = LibrarySetup.stub()
            .bootstrapForm(entry: .code, onLibraryReady: { _, _ in })
        form.edit(code: code)
        try await SnapshotTestSupport.withHostedWindow(
            CodeField(form: form)
                .environment(BugReports.recording()),
            size: NSSize(width: 400, height: 100)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(field.currentEditor() as? NSTextView)
            try await body(
                Field(form: form, editor: editor, window: window, host: host)
            )
        }
    }
}
