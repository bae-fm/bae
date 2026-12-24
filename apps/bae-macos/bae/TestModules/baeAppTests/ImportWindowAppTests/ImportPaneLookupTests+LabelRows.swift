import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The pane's label rows, each of whose fields sends the whole list, after
/// core refused the text of one. Spec §3.6.
extension ImportPaneLookupTests {
    private nonisolated static let labelRefusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The label cannot be stored."
    )

    @Test("Import stores a refused label name and the catalog number typed")
    func anImportStoresEachTextOfALabelRow() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1")
        ]
        try await Self.withRefusedLabelName(labels) { run in
            try await Self.type(
                "CAT-NEW",
                over: "CAT-1",
                of: "Catalog number",
                in: run
            )
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.importOverTypedLabel),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
            }
            #expect(try Self.field("Label", shows: "Label New", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-NEW", in: run))
            let stored = BridgeRawLabelEdit(
                name: "Label New",
                catalogNumber: "CAT-NEW"
            )
            #expect(
                run.calls("import.setCandidateLabels").last?
                    .hasSuffix("\([stored])") == true
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Removing a label with refused text leaves the next label its own")
    func removingALabelTakesItsRefusedText() async throws {
        let labels = [
            BridgeRawLabelEdit(name: "Label One", catalogNumber: "CAT-1"),
            BridgeRawLabelEdit(name: "Label Two", catalogNumber: "CAT-2"),
        ]
        try await Self.withRefusedLabelName(labels) { run in
            let remove = try run.control("Remove Label One")
            let over = try await run.overBudget(
                .importPane(.removeLabelWithRefusedText),
                settling: "the removal to be asked for",
                until: { run.calls("import.setCandidateLabels").count == 2 }
            ) {
                try HostedInput.click(remove, in: run.window)
            }
            #expect(try Self.field("Label", shows: "Label Two", in: run))
            #expect(try Self.field("Catalog number", shows: "CAT-2", in: run))
            #expect(try !Self.field("Label", shows: "Label New", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            // Nothing of the removed row is left for Import to send.
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled("the import to be asked for") {
                run.calls("import.startImport").count == 1
            }
            #expect(run.calls("import.setCandidateLabels").count == 2)
        }
    }

    /// Opens the pane on a draft with `labels`, types "Label New" over the
    /// first label's name, leaves the field, and dismisses the alert that
    /// says core refused it, then runs `body`. Core stores each later list.
    private static func withRefusedLabelName(
        _ labels: [BridgeRawLabelEdit],
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openInMainWindow { fake in
            fake.candidates.candidates.change {
                $0[ImportPaneFixture.key]?.summary?.metadataDraft.pressing
                    .labels = BridgeLabelRow.rows(labels)
            }
            let refused = Recorded(false)
            fake.candidates.write.change {
                $0 = { command, candidate in
                    var after = candidate
                    switch command {
                    case .setLabels(let next):
                        guard refused.value else {
                            refused.change { $0 = true }
                            throw labelRefusal
                        }
                        after.summary?.metadataDraft.pressing.labels =
                            BridgeLabelRow.rows(next)
                    case .startImport:
                        break
                    default:
                        throw unexpected(command)
                    }
                    return after
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await type(
                    "Label New",
                    over: "Label One",
                    of: "Label",
                    in: run
                )
                // Another field takes the focus, which sends the name.
                try HostedInput.click(
                    try run.control("Album title", as: .textField),
                    in: run.window
                )
                try await run.settled("the refusal to show") {
                    run.window.attachedSheet != nil
                }
                let alert = try #require(run.window.attachedSheet)
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.window.attachedSheet == nil
                }
                try await body(run)
            }
        }
    }

    /// Types `text` over the field named `name` that shows `old`, which keeps
    /// the focus.
    private static func type(
        _ text: String,
        over old: String,
        of name: String,
        in run: HarnessWindow
    ) async throws {
        let field = try #require(
            try run.elements(of: .textField)
                .first { node in
                    guard case .text(let value) = node.value else {
                        return false
                    }
                    return run.names(node).contains(name) && value == old
                },
            "no \(name) field shows \(old): \(run.shownWords())"
        )
        try HostedInput.click(field, in: run.window)
        try await run.settled("the \(name) field to take the keys") {
            run.isEditingText
        }
        let editor = try #require(run.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
        try HostedInput.type(text, in: run.window)
        try await run.settled()
    }
}
