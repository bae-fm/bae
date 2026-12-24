import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("AutocompleteTextField")
struct AutocompleteTextFieldTests {
    @MainActor
    @Test("ASCII completion selects the appended suffix")
    func asciiCompletionSelectsSuffix() async throws {
        let harness = AutocompleteHarness(
            suggestions: ["abcd"]
        )
        try await withField(harness) { field, _ in
            try type("ab", in: field)

            #expect(field.stringValue == "abcd")
            #expect(
                field.currentEditor()?.selectedRange
                    == NSRange(location: 2, length: 2)
            )
        }
    }

    @MainActor
    @Test("UTF-16-shorter completion inserts without crashing")
    func utf16ShorterCompletionDoesNotCrash() async throws {
        let harness = AutocompleteHarness(
            suggestions: ["\u{1EAD}x"]
        )
        try await withField(harness) { field, _ in
            try type("a\u{0323}\u{0302}", in: field)

            #expect(field.stringValue == "\u{1EAD}x")
        }
    }

    @MainActor
    @Test("UTF-16-shorter completion leaves the caret at the inserted end")
    func utf16ShorterCompletionRangeFallsBackToInsertedEnd() {
        let range = AutocompleteTextField.completionSelectionRange(
            currentText: "a\u{0323}\u{0302}",
            match: "\u{1EAD}x"
        )

        #expect(range == NSRange(location: 2, length: 0))
    }

    @MainActor
    @Test("deleting part of a completion completes nothing")
    func deletingPartOfACompletionCompletesNothing() async throws {
        let harness = AutocompleteHarness(
            suggestions: ["abcde"]
        )
        try await withField(harness) { field, window in
            try type("ab", in: field)
            let editor = try editor(of: field)
            editor.moveToEndOfDocument(nil)
            try HostedInput.keyDown(.delete, in: window)

            #expect(field.stringValue == "abcd")
            #expect(editor.selectedRange == NSRange(location: 4, length: 0))
            #expect(harness.text == "abcd")

            try HostedInput.keyDown(.delete, in: window)
            try type("d", in: field)

            #expect(field.stringValue == "abcde")
            #expect(editor.selectedRange == NSRange(location: 4, length: 1))
            #expect(harness.text == "abcde")
        }
    }

    @MainActor
    @Test("typing over a completion completes again")
    func typingOverACompletionCompletesAgain() async throws {
        let harness = AutocompleteHarness(
            suggestions: ["abcd"]
        )
        try await withField(harness) { field, _ in
            try type("ab", in: field)
            try type("c", in: field)

            #expect(field.stringValue == "abcd")
            #expect(
                field.currentEditor()?.selectedRange
                    == NSRange(location: 3, length: 1)
            )
        }
    }

    /// The undo puts a letter back, and the field leaves it at that.
    @MainActor
    @Test("undoing a deletion completes nothing")
    func undoingADeletionCompletesNothing() async throws {
        let harness = AutocompleteHarness(
            suggestions: ["abcd"]
        )
        harness.take("abc")
        try await withField(harness) { field, window in
            let editor = try editor(of: field)
            editor.moveToEndOfDocument(nil)
            try HostedInput.keyDown(.delete, in: window)
            #expect(field.stringValue == "ab")

            let undoManager = try #require(editor.undoManager)
            undoManager.undo()

            #expect(field.stringValue == "abc")
        }
    }

    /// A field that is off looks like one that is on and dimmed as a whole, as
    /// the boxed fields beside it do. AppKit's own dimming of the text does not
    /// add to it.
    @MainActor
    @Test("a field that is off is drawn dimmed as a whole")
    func offDimsAsAWhole() async throws {
        let field = AutocompleteTextField(
            text: "Low Tide Hours",
            onTextChange: { _ in },
            placeholder: "Album Title",
            suggestions: []
        )
        .frame(width: 200)
        let size = NSSize(width: 200, height: 40)

        let dimmed = try await SnapshotTestSupport.picture(
            of: field.opacity(ThemeOpacity.off),
            size: size
        )
        let off = try await SnapshotTestSupport.picture(
            of: field.disabled(true),
            size: size
        )

        #expect(off == dimmed)
    }

    @MainActor
    @Test("a field turned off while typed into gives up the keyboard")
    func turningOffEndsTheEditing() async throws {
        var endings = 0
        func field(off: Bool, focusRequest: Int = 0) -> some View {
            AutocompleteTextField(
                text: "Low Tide Hours",
                onTextChange: { _ in },
                placeholder: "Album Title",
                suggestions: [],
                focusRequest: focusRequest,
                onEditingEnded: { endings += 1 }
            )
            .disabled(off)
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(off: false),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(editor, in: window)
            _ = try #require(editor.currentEditor())

            host.rootView.content = field(off: true)
            try await SnapshotTestSupport.untilWindows {
                editor.currentEditor() == nil
            }
            #expect(endings == 1)
            #expect(!editor.acceptsFirstResponder)

            host.rootView.content = field(off: true, focusRequest: 1)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.currentEditor() == nil)
        }
    }

    /// The field hosted and being edited, for the length of `body`.
    @MainActor
    private func withField(
        _ harness: AutocompleteHarness,
        _ body: (NSTextField, NSWindow) throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            AutocompleteTextField(
                text: harness.text,
                onTextChange: harness.take,
                placeholder: "Album Title",
                suggestions: harness.suggestions
            ),
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(field, in: window)
            _ = try #require(field.currentEditor())
            try body(field, window)
        }
    }

    @MainActor
    private func editor(of field: NSTextField) throws -> NSTextView {
        try #require(field.currentEditor() as? NSTextView)
    }

    /// Puts `text` in over the selection, as typing it does.
    @MainActor
    private func type(_ text: String, in field: NSTextField) throws {
        let editor = try editor(of: field)
        editor.insertText(text, replacementRange: editor.selectedRange())
    }
}

@MainActor
private struct AutocompleteHarness {
    let suggestions: [String]
    private let holder = TextHolder()

    @MainActor
    var text: String { holder.text }

    @MainActor
    func take(_ text: String) {
        holder.text = text
    }
}

@Observable
@MainActor
private final class TextHolder {
    var text = ""
}
