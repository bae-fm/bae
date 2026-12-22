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
        try await withField(harness) { field in
            complete("ab", in: field)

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
        try await withField(harness) { field in
            complete("a\u{0323}\u{0302}", in: field)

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
        _ body: (NSTextField) throws -> Void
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
            try body(field)
        }
    }

    @MainActor
    private func complete(_ text: String, in field: NSTextField) {
        field.stringValue = text
        field.delegate?.controlTextDidChange?(
            Notification(
                name: NSControl.textDidChangeNotification,
                object: field
            )
        )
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
