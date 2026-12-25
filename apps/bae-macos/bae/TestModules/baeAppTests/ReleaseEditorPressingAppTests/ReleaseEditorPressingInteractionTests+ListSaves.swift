import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Save pressed while core has yet to answer a change of a list of the pressing. Spec
/// §3.8.
extension ReleaseEditorPressingInteractionTests {
    @Test("Save goes on when later text replaces a label's waiting name")
    func savingAfterAReplacedList() async throws {
        let store: EditorFixture.Save = { _, form, _ in
            (EditorFixture.album.album.id, form)
        }
        try await EditorFixture.open(
            handle: EditorFixture.handle(save: store),
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let field = try run.textField(
                showing: "Label A",
                in: sheet
            )
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.saveOverAReplacedLabelList),
                settling: "the save to be asked for",
                until: { run.calls("saveReleaseEdit").count == 1 }
            ) {
                // The second text replaces the first before core has it.
                try EditorFixture.type("Label X", into: field, in: run)
                try HostedInput.keyDown(.return, in: sheet)
                try EditorFixture.type("Label Y", into: field, in: run)
                try HostedInput.keyDown(.return, in: sheet)
                try run.press(save)
            }
            let replacement = BridgeLabelChange.name(
                id: BridgeRawLabelEdit(
                    name: "Label A",
                    catalogNumber: "AB 100"
                )
                .id,
                name: "Label Y"
            )
            #expect(
                run.calls("releaseEdit.withLabelChanges").last
                    == "\([replacement])"
            )
            #expect(run.window.attachedSheet == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save keeps saying why core refused a label change it waited for")
    func aRefusedListStaysShown() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "The label cannot be stored."
        )
        let changes = Recorded(0)
        let handle = EditorFixture.handle(change: { before, edit in
            var after = try EditorFixture.change(before, edit)
            after.readFailure = nil
            if case .labels = edit {
                if changes.value == 0 { after.readFailure = refusal }
                changes.change { $0 += 1 }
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
                settling: "both changes to be asked for",
                until: { run.calls("releaseEdit.withLabelChanges").count == 2 }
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
}
