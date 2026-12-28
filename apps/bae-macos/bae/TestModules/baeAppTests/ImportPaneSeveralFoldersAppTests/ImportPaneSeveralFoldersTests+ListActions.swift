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

/// *Import* and a command of the import list over a list of two folders,
/// while core has yet to answer a write of one of them. Spec §3.6.
extension ImportPaneSeveralFoldersTests {
    @Test("Import waits for a clear of a selection of two folders")
    func anImportWaitsForAClearRunOverTwoFolders() async throws {
        try await Self.withBothCleared { run in
            let over = try await run.overBudget(
                .importPane(.importOverPendingListAction),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: Self.selectionCall))
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import runs when core fails a selection's clear on the other folder")
    func aClearRefusedForTheOtherFolderLeavesTheImport() async throws {
        let stated = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)?
                .addingContext(ImportPaneFixture.secondTitle)
        )
        try await Self.withBothCleared(refusingOther: true) { run in
            let over = try await run.overBudget(
                .importPane(.importOverPendingListAction),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: Self.selectionCall))
            }
            try await run.settled()
            try await run.closeAlert(saying: stated.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Clears the metadata of both folders of a two-folder list from their
    /// selection, then presses *Import* on the fixture folder's pane, and runs
    /// `body` with core's answer to the clear held. When `refusingOther`, core
    /// answers that the clear failed on the second folder.
    private static func withBothCleared(
        refusingOther: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: ImportPaneFixture.candidateWithAnUnboundSheet
        ) { fake in
            ImportPaneFixture.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: .clearMetadata
            )
            fake.list.allKeys.change { $0 = { _ in bothKeys } }
            let failures =
                refusingOther
                ? [
                    BridgeSelectionActionFailure(
                        candidateKey: ImportPaneFixture.secondKey,
                        name: ImportPaneFixture.secondTitle,
                        error: ImportPaneFixture.titleRefusal
                    )
                ] : []
            fake.list.selectionAction.change { $0 = { _, _, _ in failures } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: selectionCall)
                let table = try await selectBothRows(in: run)
                try await clearBothFolders(in: run)
                try await run.settled("the clear to be sent") {
                    run.calls(selectionCall).count == 1
                }
                try await showFirstFolderAlone(of: table, in: run)
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(run.calls("import.startImport").isEmpty)
                try await body(run)
            }
        }
    }

    @Test(
        "A row's Import sends the text typed while it waits for another folder's field"
    )
    func aRowsImportSendsTheTextTypedWhileItWaitsForAnotherFoldersField()
        async throws
    {
        let write = "import.setCandidateEditField"
        try await ImportPaneFixture.openInMainWindow { fake in
            ImportPaneFixture.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(to: fake, offering: .import)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write)
                try await ImportPaneFixture.typeAlbumTitle(
                    "First Title",
                    in: run
                )
                try run.rightClick(row: 1, in: ImportListFixture.table(in: run))
                try await OpenMenu.choose(
                    BridgeCandidateAction.import.rowLabel
                )
                try await run.settled("the first title to be sent") {
                    run.calls(write).count == 1
                }
                try await ImportPaneFixture.typeAlbumTitle(
                    "Second Title",
                    in: run
                )
                let over = try await run.overBudget(
                    .importPane(.writeTitleTypedWhileRowImportWaits),
                    settling: "the second title to be sent",
                    until: { run.calls(write).count == 2 }
                ) {
                    #expect(run.app.line.handOnHeld(call: write))
                }
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(run.app.line.handOnHeld(call: write))
                try await run.settled("the import to be asked for") {
                    run.calls(Self.selectionCall).count == 1
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
