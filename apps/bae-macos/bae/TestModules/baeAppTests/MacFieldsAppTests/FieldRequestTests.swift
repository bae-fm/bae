import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import FormFields
@testable import MacComponents
@testable import MacServices
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What a screen reader or voice control asks of a field.
@MainActor
struct FieldRequestTests {
    @Test
    func aDisabledFieldIgnoresRequests() async throws {
        var text = "Paper kites"
        func field(off: Bool) -> some View {
            BoxedTextEditor(
                text: Binding(get: { text }, set: { text = $0 })
            )
            .disabled(off)
        }
        try await SnapshotTestSupport.withHostedWindow(
            field(off: true),
            size: NSSize(width: 280, height: 32)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            try askToSelect(NSRange(location: 0, length: 5), of: editor)
            try askToSet("Harbour", of: editor)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.currentEditor() == nil)
            #expect(editor.stringValue == "Paper kites")
            #expect(text == "Paper kites")

            // The same requests reach a field that is on.
            host.rootView.content = field(off: false)
            try await SnapshotTestSupport.settle(host)
            try askToSet("Harbour", of: editor)
            try await SnapshotTestSupport.settle(host)
            #expect(editor.stringValue == "Harbour")
            #expect(text == "Harbour")
        }
    }

    @Test
    func aNewValueFollowsTheFieldsKind() async throws {
        var pin = "12"
        try await withTextField(
            MacPinField(
                digits: 4,
                value: Binding(get: { pin }, set: { pin = $0 })
            )
            .environment(BugReports.recording())
        ) { _, editor in
            try askToSet("3a4 5b67", of: editor)
            try await SnapshotTestSupport.settle(editor)
            #expect(editor.stringValue == "3456")
            #expect(pin == "3456")
            try askToSet("", of: editor)
            try await SnapshotTestSupport.settle(editor)
            #expect(editor.stringValue == "")
            #expect(pin == "")
        }

        var password = "tide"
        try await withTextField(
            BoxedTextEditor(
                text: Binding(get: { password }, set: { password = $0 }),
                kind: .secret
            )
        ) { window, editor in
            try askToSet("harbour", of: editor)
            try await SnapshotTestSupport.settle(editor)
            #expect(password == "harbour")
            // The Mac's password field keeps Undo, which takes the new value
            // back as one step.
            try HostedInput.undo(in: window)
            try await SnapshotTestSupport.settle(editor)
            #expect(password == "tide")
        }
    }

    /// The field loses a value that it can't type, which the app's error
    /// alert tells the person.
    @Test
    func aValueThatIsNoTextTellsThePerson() async throws {
        let uiStore = UiStore()
        try await withTextField(
            BoxedTextEditor(text: .constant("Paper kites"))
                .environment(uiStore)
                .environment(BugReports.recording())
        ) { _, editor in
            try element(of: editor).setAccessibilityValue(7)

            #expect(uiStore.lastError?.isBug == true)
            #expect(editor.stringValue == "Paper kites")
        }
    }

    private func withTextField(
        _ field: some View,
        _ body: (NSWindow, NSTextField) async throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            field,
            size: NSSize(width: 280, height: 60)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            try await body(window, editor)
        }
    }

    /// Asks `field` for `text` as its value, as a screen reader does: with a
    /// setter only when the field's element offers it.
    private func askToSet(_ text: String, of field: NSTextField) throws {
        let element = try element(of: field)
        let setter = #selector(
            (any NSAccessibilityProtocol).setAccessibilityValue(_:)
        )
        if element.isAccessibilitySelectorAllowed(setter) {
            element.setAccessibilityValue(text)
        }
    }

    private func askToSelect(_ range: NSRange, of field: NSTextField) throws {
        let element = try element(of: field)
        let setter = #selector(
            (any NSAccessibilityProtocol).setAccessibilitySelectedTextRange(_:)
        )
        if element.isAccessibilitySelectorAllowed(setter) {
            element.setAccessibilitySelectedTextRange(range)
        }
    }

    /// The element a screen reader sees for `field`.
    private func element(
        of field: NSTextField
    ) throws -> any NSAccessibilityProtocol {
        try #require(
            NSAccessibility.unignoredDescendant(of: field)
                as? any NSAccessibilityProtocol
        )
    }
}
