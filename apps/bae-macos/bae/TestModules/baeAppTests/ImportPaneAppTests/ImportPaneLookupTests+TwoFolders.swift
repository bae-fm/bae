import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A Found list of the fixture's folder and a second one, and what the person
/// does with its two rows.
extension ImportPaneLookupTests {
    @Test("A change refused after a Skip does not stop it")
    func aChangeRefusedAfterASkipDoesNotStopIt() async throws {
        let clear = PendingWrite.clearMetadata
        let skip = "importList.runSelectionAction"
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .typedTitle
            )
            ImportPaneFixture.addSecondFolder(to: fake, offeringBoth: .skip)
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: clear.call)
                try await Self.showSecondFolder(in: run)
                try await clear.press(in: run)
                try await run.settled("the clear to be sent") {
                    run.calls(clear.call).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Skip selected 2"),
                    in: run.window
                )
                try await run.settled()
                // The first folder, whose writes had ended when Skip was pressed.
                try await Self.showFirstFolderAlone(of: table, in: run)
                try await ImportPaneFixture.typeAlbumTitle(
                    LaterChange.title,
                    in: run
                )
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the refusal to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(saying: refusal.line)
                #expect(run.calls(skip).isEmpty)
                let over = try await run.overBudget(
                    .importPane(.skipAfterLaterRefusedTitle),
                    settling: "Skip to be sent",
                    until: { run.calls(skip).count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: clear.call))
                }
                try await run.settled()
                #expect(run.calls(skip).count == 1, "\(run.calls(skip))")
                #expect(run.window.attachedSheet == nil)
                #expect(table.selectedRowIndexes == [0])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    nonisolated static let bothKeys = [
        ImportPaneFixture.key, ImportPaneFixture.secondKey,
    ]

    /// Clicks the second folder's row and returns once the pane reads that
    /// folder.
    static func showSecondFolder(in run: HarnessWindow) async throws {
        try HostedInput.click(row: 1, in: ImportListFixture.table(in: run))
        try await run.settled("the second folder's pane to show") {
            run.calls("importCandidateLeftOut.setId").last
                == ImportPaneFixture.secondKey.base64EncodedString()
        }
    }

    /// Selects the fixture folder's row, and waits for its reads to be asked
    /// for.
    static func showFirstFolder(in run: HarnessWindow) async throws {
        try HostedInput.click(row: 0, in: try ImportListFixture.table(in: run))
        try await run.settled("the first folder's pane to show") {
            run.calls("importCandidateLeftOut.setId").last
                == ImportPaneFixture.encodedKey
        }
    }

    /// Selects both rows of the list with Select All, and returns its table.
    static func selectBothRows(
        in run: HarnessWindow
    ) async throws -> NSTableView {
        let table = try ImportListFixture.table(in: run)
        try #require(HostedInput.focus(table, in: run.window))
        try run.key(.a, modifiers: .command)
        try await run.settled("the two rows to be selected") {
            table.selectedRowIndexes == [0, 1]
        }
        return table
    }

    /// Presses *Unlink* on each of the two folders' panes and selects both,
    /// with core's answers held.
    static func unlinkBothFolders(
        in run: HarnessWindow
    ) async throws -> NSTableView {
        let unlink = PendingWrite.unlink.call
        try await PendingWrite.unlink.press(in: run)
        try await run.settled("the first write to be sent") {
            run.calls(unlink).count == 1
        }
        try await showSecondFolder(in: run)
        try await PendingWrite.unlink.press(in: run)
        try await run.settled("the second write to be sent") {
            run.calls(unlink).count == 2
        }
        return try await selectBothRows(in: run)
    }

    /// Confirms *Clear metadata* from the pane of a selection of both rows.
    static func clearBothFolders(in run: HarnessWindow) async throws {
        let command = BridgeCandidateAction.clearMetadata
        try HostedInput.click(
            try run.control("Clear metadata 2"),
            in: run.window
        )
        let question = try await run.openSheet()
        HostedInput.press(
            try run.button(command.label(count: 2), of: question)
        )
        try await run.settled("the question to close") {
            run.window.attachedSheet == nil
        }
    }

    /// Deselects the fixture folder's row, and presses *Import* on the pane
    /// of the folder that stays selected.
    static func importOtherFolder(
        of table: NSTableView,
        in run: HarnessWindow
    ) async throws {
        try HostedInput.click(row: 0, in: table, modifiers: .command)
        try await run.settled("the other folder's pane to show") {
            (try? run.control("Import")) != nil
        }
        try HostedInput.click(try run.control("Import"), in: run.window)
    }

    /// From a selection of both rows, shows the fixture folder's pane again.
    static func showFirstFolderAlone(
        of table: NSTableView,
        in run: HarnessWindow
    ) async throws {
        try HostedInput.click(row: 1, in: table, modifiers: .command)
        try await run.settled("the first folder's pane to show") {
            (try? run.control("Audio file", as: .popUpButton)) != nil
        }
    }
}
