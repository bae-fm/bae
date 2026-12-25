import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Save pressed while core has yet to answer a list of the pressing. Spec
/// §3.8.
extension ReleaseEditorPressingInteractionTests {
    @Test("Save goes on when later text replaces a waiting label list")
    func savingAfterAReplacedList() async throws {
        let store: EditorFixture.Save = { _, form, _ in
            (EditorFixture.album.album.id, form)
        }
        try await EditorFixture.open(
            handle: EditorFixture.handle(save: store),
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let field = try Self.field(showing: "Label A", in: sheet)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.saveOverAReplacedLabelList),
                settling: "the save to be asked for",
                until: { run.calls("saveReleaseEdit").count == 1 }
            ) {
                // The second text replaces the first before its list's turn.
                try EditorFixture.type("Label X", into: field, in: run)
                try HostedInput.keyDown(.return, in: sheet)
                try EditorFixture.type("Label Y", into: field, in: run)
                try HostedInput.keyDown(.return, in: sheet)
                try run.press(save)
            }
            let labels = [
                BridgeRawLabelEdit(name: "Label Y", catalogNumber: "AB 100"),
                BridgeRawLabelEdit(name: "Label B", catalogNumber: "CL 719"),
            ]
            #expect(run.calls("releaseEdit.withLabels").last == "\(labels)")
            #expect(run.window.attachedSheet == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save keeps saying why core refused a list it waited for")
    func aRefusedListStaysShown() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "The label cannot be stored."
        )
        let lists = Recorded(0)
        let handle = EditorFixture.handle(change: { before, edit in
            var after = try EditorFixture.change(before, edit)
            after.readFailure = nil
            if case .labels = edit {
                if lists.value == 0 { after.readFailure = refusal }
                lists.change { $0 += 1 }
            }
            return after
        })
        try await EditorFixture.open(handle: handle) { run in
            _ = try await EditorFixture.openWithEditedTitle(in: run)
            let add = try await run.layerElement("Add label")
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.saveAfterARefusedLabelList),
                settling: "both lists to be asked for",
                until: { run.calls("releaseEdit.withLabels").count == 2 }
            ) {
                try run.press(add)
                try run.press(add)
                try run.press(save)
            }
            let line = try #require(DisplayError(refusal)).line
            let sheet = try #require(run.window.attachedSheet)
            #expect(
                try run.layerWords(in: sheet).contains { $0.contains(line) }
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The editor's text field that shows `value`.
    private static func field(showing value: String, in sheet: NSWindow)
        throws -> LayerControl
    {
        let node = try #require(
            try AccessibilityTree.layerNodes(in: sheet)
                .first { node in
                    guard node.role == "AXTextField",
                        case .text(let text) = node.value
                    else { return false }
                    return text == value
                },
            "no field shows \(value)"
        )
        return LayerControl(window: sheet, node: node)
    }
}
