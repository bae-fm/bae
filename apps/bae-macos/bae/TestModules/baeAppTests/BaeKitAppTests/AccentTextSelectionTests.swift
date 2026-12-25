import AppKit
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Accent text selection")
@MainActor
struct AccentTextSelectionTests {
    /// The field's cell colours its editor as AppKit sets the editor up, so
    /// an accent chosen while the field is being edited reaches the editor
    /// through the window.
    @Test("a field being edited takes a newly chosen accent")
    func aFieldBeingEditedTakesANewAccent() async throws {
        let chosen = ChosenAccent()
        try await SnapshotTestSupport.withHostedWindow(
            AccentedField(chosen: chosen),
            size: NSSize(width: 200, height: 40)
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            #expect(window.makeFirstResponder(field))
            let editor = try #require(window.firstResponder as? NSTextView)
            try SnapshotTestSupport.expectColours(
                of: editor,
                in: window,
                are: .orchid
            )

            chosen.accent = .mint
            try await SnapshotTestSupport.settle(host)
            try SnapshotTestSupport.expectColours(
                of: editor,
                in: window,
                are: .mint
            )
        }
    }
}

@MainActor
@Observable
private final class ChosenAccent {
    var accent = AccentChoice.orchid
}

private struct AccentedField: View {
    let chosen: ChosenAccent

    var body: some View {
        EditedField()
            .appearance(mode: .dark, accent: chosen.accent, tone: .midnight)
    }
}

/// A field whose cell keeps the accent it was made with.
private struct EditedField: NSViewRepresentable {
    func makeNSView(context: Context) -> NSTextField {
        let field = NSTextField()
        field.useEditedCell(
            EditedTextFieldCell(
                accent: context.environment.accentChoice,
                bugs: EditBugs(reportingTo: nil, onBug: { _ in })
            )
        )
        field.stringValue = "Home music"
        return field
    }

    func updateNSView(_: NSTextField, context _: Context) {}
}
