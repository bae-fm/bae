import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Import* pressed while core has yet to answer a command of the import list
/// that writes the folder's draft. Spec §3.6.
extension ImportPaneLookupTests {
    /// A command of the import list that writes a folder's draft.
    enum ListAction: CaseIterable {
        case clearMetadata, resetToFileMetadata

        var action: BridgeCandidateAction {
            switch self {
            case .clearMetadata: .clearMetadata
            case .resetToFileMetadata: .resetToFileMetadata
            }
        }
    }

    private static let listActionCall = "importList.runSelectionAction"

    @Test(
        "Import waits for a list's command that writes the folder's draft",
        arguments: ListAction.allCases
    )
    func anImportWaitsForAListAction(_ command: ListAction) async throws {
        try await Self.withListAction(command, refusing: false) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.importOverPendingListAction),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(run.calls("import.startImport").isEmpty)
                #expect(
                    run.app.line.handOnHeld(call: Self.listActionCall)
                )
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Import starts nothing when core refuses a list's command on the folder",
        arguments: ListAction.allCases
    )
    func anImportAfterARefusedListActionSendsNothing(
        _ command: ListAction
    ) async throws {
        let stated = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)?
                .addingContext(ImportPaneFixture.title)
        )
        try await Self.withListAction(command, refusing: true) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.refuseImportOverPendingListAction),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(
                    run.app.line.handOnHeld(call: Self.listActionCall)
                )
            }
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            let alert = try #require(run.window.attachedSheet)
            #expect(
                try run.alertWords(in: alert)
                    .contains { $0.contains(stated.line) }
            )
            try await Self.dismissAlert(in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A title typed while a list's command runs is written after it")
    func aTitleTypedDuringAListActionIsWrittenAfterIt() async throws {
        let title = "Edited Album Title"
        try await Self.withListAction(.clearMetadata, refusing: false) {
            run in
            try await ImportPaneFixture.typeAlbumTitle(title, in: run)
            try HostedInput.keyDown(.return, in: run.window)
            try await run.settled()
            #expect(run.calls("import.setCandidateEditField").isEmpty)
            let over = try await run.overBudget(
                .importPane(.writeTitleAfterListAction),
                settling: "the title to be sent",
                until: {
                    run.calls("import.setCandidateEditField").count == 1
                }
            ) {
                #expect(
                    run.app.line.handOnHeld(call: Self.listActionCall)
                )
            }
            try await run.settled()
            #expect(try Self.field("Album title", shows: title, in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Runs `command` from the menu of the folder's row and confirms it, then
    /// runs `body` with core's answer to it held. When `refusing`, core
    /// answers that the command failed on the folder.
    private static func withListAction(
        _ command: ListAction,
        refusing: Bool,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openInMainWindow { fake in
            answerPendingWrites(on: fake, refusing: false)
            offer(command.action, in: fake)
            let failures =
                refusing
                ? [
                    BridgeSelectionActionFailure(
                        candidateKey: ImportPaneFixture.key,
                        name: ImportPaneFixture.title,
                        error: ImportPaneFixture.titleRefusal
                    )
                ] : []
            fake.list.selectionAction.change { $0 = { _, _, _ in failures } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: listActionCall)
                let table = try ImportListFixture.table(in: run)
                let row = table.rect(ofRow: 0)
                let point = table.convert(
                    NSPoint(x: row.midX, y: row.midY),
                    to: nil
                )
                try run.rightClick(
                    at: CGPoint(
                        x: point.x,
                        y: run.window.frame.height - point.y
                    )
                )
                try await OpenMenu.choose(command.action.rowLabel)
                let alert = try await run.openSheet()
                HostedInput.press(
                    try run.button(
                        command.action.label(count: 1),
                        of: alert
                    )
                )
                try await run.settled("the command to be sent") {
                    run.window.attachedSheet == nil
                        && run.calls(listActionCall).count == 1
                }
                try await body(run)
            }
        }
    }

    /// Lists the fixture's folder alone, on a row that offers `action`.
    private static func offer(
        _ action: BridgeCandidateAction,
        in fake: FakeImport
    ) {
        var item = ImportListFixture.item(ImportPaneFixture.title)
        if case .candidate(let stableKey, var row, let group) = item {
            row.live.offers = [.fixture(action, count: 1, enabled: true)]
            item = .candidate(stableKey: stableKey, row: row, group: group)
        }
        let rows = [item]
        fake.list.fixture.change {
            $0 = ImportPaneFixture.fixture(rows: rows)
        }
    }
}
