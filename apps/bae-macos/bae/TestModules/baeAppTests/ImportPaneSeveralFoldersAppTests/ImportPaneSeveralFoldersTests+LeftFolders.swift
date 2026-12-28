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

/// *Import* and changes of a folder that the person leaves, or leaves and
/// shows again, while core has yet to answer one of its writes. Spec §3.6.
extension ImportPaneSeveralFoldersTests {
    private static let titleWrite = "import.setCandidateEditField"

    @Test(
        "A title typed after returning to a folder is written after the one core owes"
    )
    func aChangeAfterReturningToAFolderFollowsTheOneCoreOwes() async throws {
        let write = Self.titleWrite
        try await Self.withTwoFolders(holding: write) { run in
            try await Self.storeTitle("First Title", in: run)
            try await ImportPaneFixture.showSecondFolder(in: run)
            try await Self.showFirstFolder(in: run)
            try await ImportPaneFixture.typeAlbumTitle("Second Title", in: run)
            try HostedInput.keyDown(.return, in: run.window)
            try await run.settled()
            #expect(run.calls(write).count == 1)
            let over = try await run.overBudget(
                .importPane(.writeTitleAfterReturningToFolder),
                settling: "the second title to be sent",
                until: { run.calls(write).count == 2 }
            ) {
                #expect(run.app.line.handOnHeld(call: write))
            }
            #expect(run.app.line.handOnHeld(call: write))
            try await run.settled()
            #expect(
                try run.field("Album title", shows: "Second Title")
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Import waits for a title typed before the person left the folder and returned"
    )
    func anImportWaitsForAChangeOfAFolderLeftAndShownAgain() async throws {
        let write = Self.titleWrite
        try await Self.withTwoFolders(holding: write) { run in
            try await Self.storeTitle("First Title", in: run)
            try await ImportPaneFixture.showSecondFolder(in: run)
            try await Self.showFirstFolder(in: run)
            try await ImportPaneFixture.importOnceAnswered(
                write,
                budget: .importOverTitleOfReturnedFolder,
                in: run
            )
        }
    }

    @Test(
        "Import waits for a cover dropped before the person left the folder and returned"
    )
    func anImportWaitsForTheCoverOfAFolderLeftAndShownAgain() async throws {
        let drop = PendingWrite.droppedCover
        try await Self.withTwoFolders(takesKey: false, holding: drop.call) {
            run in
            try await drop.press(in: run)
            try await run.settled("the cover to be sent") {
                run.calls(drop.call).count == 1
            }
            try await ImportPaneFixture.showSecondFolder(in: run)
            try await Self.showFirstFolder(in: run)
            try await ImportPaneFixture.importOnceAnswered(
                drop.call,
                budget: .importOverPendingWrite,
                in: run
            )
        }
    }

    @Test(
        "Import waiting for a field starts nothing once another folder is selected"
    )
    func leavingTheFolderWhileTheFieldIsStoredImportsNothing() async throws {
        let write = Self.titleWrite
        try await Self.withTwoFolders(holding: write) { run in
            try await ImportPaneFixture.typeAlbumTitle("First Title", in: run)
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled("the title to be sent") {
                run.calls(write).count == 1
            }
            try await ImportPaneFixture.showSecondFolder(in: run)
            let over = try await run.overBudget(
                .importPane(.answerTitleOfLeftFolder)
            ) {
                #expect(run.app.line.handOnHeld(call: write))
            }
            #expect(run.calls("import.startImport").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import pressed while the shown folder is read again runs")
    func anImportPressedWhileTheShownFolderIsReadAgainRuns() async throws {
        let write = Self.titleWrite
        let read = "ImportCandidateLeftOutSubscription"
        try await Self.withTwoFolders(holding: write) { run in
            // The pane draws the first folder until each read of the second
            // has answered, so leaving the second unanswered and coming back
            // reads the shown folder again.
            run.app.line.hold(read: read)
            try await ImportPaneFixture.showSecondFolder(in: run)
            try await Self.showFirstFolder(in: run)
            try await ImportPaneFixture.typeAlbumTitle("First Title", in: run)
            try HostedInput.click(try run.control("Import"), in: run.window)
            try await run.settled("the title to be sent") {
                run.calls(write).count == 1
            }
            #expect(run.app.line.handOn(read: read))
            try await run.settled()
            let over = try await run.overBudget(
                .importPane(.importOverTypedTitle),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: write))
                try await run.settled()
                // Core's answer to the write returns once the app has taken
                // each read it changed, the held one included.
                #expect(run.app.line.handOn(read: read))
            }
            #expect(
                run.calls("import.startImport")
                    == [ImportPaneFixture.encodedKey]
            )
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the pane on the fixture's folder, in a list with a second one, and
    /// runs `body` with core's answer to each call of `call` held.
    private static func withTwoFolders(
        takesKey: Bool = true,
        holding call: String,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            takesKey: takesKey,
            candidate: ImportPaneFixture.candidateWithAnUnboundSheet
        ) { fake in
            ImportPaneFixture.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(to: fake)
        } _: { run in
            try await run.withKeyFocusIfWindowTakesKey {
                run.app.line.hold(call: call)
                try await body(run)
            }
        }
    }

    /// Types `title` into the album title and stores it with Return.
    private static func storeTitle(
        _ title: String,
        in run: HarnessWindow
    ) async throws {
        try await ImportPaneFixture.typeAlbumTitle(title, in: run)
        try HostedInput.keyDown(.return, in: run.window)
        try await run.settled("the title to be sent") {
            run.calls(titleWrite).count == 1
        }
    }
}
