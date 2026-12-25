import AppKit
import FormFields
import SwiftUI
import Testing

@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct FieldActionsTests {
    @Test
    func returnRunsTheLatestSubmitAction() async throws {
        var ran: [String] = []
        func field(_ action: String) -> some View {
            BoxedTextEditor(text: .constant(""))
                .onFieldSubmit { ran.append(action) }
        }
        try await withFocusedField(field("first")) { window, host in
            host.rootView.content = field("second")
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyDown(.return, in: window)

            #expect(ran == ["second"])
        }
    }

    @Test
    func escapeRunsTheLatestEscapeAction() async throws {
        var ran: [String] = []
        func field(_ action: String) -> some View {
            BoxedTextEditor(text: .constant(""))
                .onFieldEscape { ran.append(action) }
        }
        try await withFocusedField(field("first")) { window, host in
            host.rootView.content = field("second")
            try await SnapshotTestSupport.settle(host)
            try HostedInput.keyDown(.escape, in: window)

            #expect(ran == ["second"])
        }
    }

    /// AppKit's own Return ends the field's editing, which a field with a
    /// submit action keeps.
    @Test
    func withNoActionTheFieldKeepsItsKeys() async throws {
        var focused = false
        var reported: [Bool] = []
        let field = BoxedTextEditor(
            text: .constant(""),
            focused: Binding(
                get: { focused },
                set: {
                    focused = $0
                    reported.append($0)
                }
            )
        )
        try await withFocusedField(field) { window, host in
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.settle(host)

            #expect(reported == [true, false])
        }
    }

    /// Hosts `field` with the keyboard in it for the length of `body`.
    private func withFocusedField<Field: View>(
        _ field: Field,
        _ body: (NSWindow, HostedView<Field>) async throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            field,
            size: NSSize(width: 280, height: 32)
        ) { window, host in
            host.layoutSubtreeIfNeeded()
            let editor = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            HostedInput.focus(editor, in: window)
            try await SnapshotTestSupport.settle(host)
            try await body(window, host)
        }
    }
}
