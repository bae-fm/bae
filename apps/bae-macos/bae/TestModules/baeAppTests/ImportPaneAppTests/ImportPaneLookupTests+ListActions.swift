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
            try await run.closeAlert(saying: stated.line)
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

    @Test("A list's command waits for the text it sent, not for later text")
    func aTitleRetypedDuringAListActionIsWrittenAfterIt() async throws {
        let write = "import.setCandidateEditField"
        let command = ListAction.clearMetadata
        try await ImportPaneFixture.openInMainWindow { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            Self.offer(command.action, in: fake)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write)
                run.app.line.hold(call: Self.listActionCall)
                try await ImportPaneFixture.typeAlbumTitle(
                    "First Title",
                    in: run
                )
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls(write).count == 1
                }
                try await Self.confirm(command, in: run)
                try await run.settled("the question to close") {
                    run.window.attachedSheet == nil
                }
                try await ImportPaneFixture.typeAlbumTitle(
                    "Second Title",
                    in: run
                )
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled()
                #expect(run.calls(Self.listActionCall).isEmpty)
                let over = try await run.overBudget(
                    .importPane(.writeTitleRetypedDuringListAction),
                    settling: "the second title to be sent",
                    until: { run.calls(write).count == 2 }
                ) {
                    #expect(run.app.line.handOnHeld(call: write))
                    try await run.settled("the command to be sent") {
                        run.calls(Self.listActionCall).count == 1
                    }
                    #expect(run.calls(write).count == 1)
                    #expect(
                        run.app.line.handOnHeld(call: Self.listActionCall)
                    )
                }
                #expect(run.app.line.handOnHeld(call: write))
                try await run.settled()
                #expect(
                    try Self.field(
                        "Album title",
                        shows: "Second Title",
                        in: run
                    )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Import waits for a list's command confirmed just before the press",
        arguments: ListAction.allCases
    )
    func anImportPressedAsAListActionIsConfirmedWaits(
        _ command: ListAction
    ) async throws {
        var start: AccessibilityTree.Node?
        func findImport(in run: HarnessWindow) throws {
            start = try run.control("Import")
        }
        // The press reaches the app in the turn that confirms the command,
        // before the command reaches core.
        func pressImport(in run: HarnessWindow) throws {
            try HostedInput.press(try #require(start), in: run.window)
        }
        try await Self.withListAction(
            command,
            refusing: false,
            atConfirm: pressImport,
            beforeCommand: findImport
        ) { run in
            #expect(run.calls("import.startImport").isEmpty)
            let over = try await run.overBudget(
                .importPane(.importOverJustConfirmedListAction),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: Self.listActionCall))
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import waits for a clear of a selection of two folders")
    func anImportWaitsForAClearRunOverTwoFolders() async throws {
        try await Self.withBothCleared { run in
            let over = try await run.overBudget(
                .importPane(.importOverPendingListAction),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: Self.listActionCall))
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
                #expect(run.app.line.handOnHeld(call: Self.listActionCall))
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
            candidate: candidateWithAnUnboundSheet
        ) { fake in
            answerPendingWrites(on: fake, refusing: false)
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
                run.app.line.hold(call: listActionCall)
                let table = try await selectBothRows(in: run)
                try await clearBothFolders(in: run)
                try await run.settled("the clear to be sent") {
                    run.calls(listActionCall).count == 1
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
            Self.answerPendingWrites(on: fake, refusing: false)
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
                #expect(run.calls(Self.listActionCall).isEmpty)
                #expect(run.app.line.handOnHeld(call: write))
                try await run.settled("the import to be asked for") {
                    run.calls(Self.listActionCall).count == 1
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Runs `command` from the menu of the folder's row and confirms it, then
    /// runs `body` with core's answer to it held. When `refusing`, core
    /// answers that the command failed on the folder. `beforeCommand` runs
    /// before the row's menu opens, and `atConfirm` in the turn of the press
    /// that confirms the command.
    private static func withListAction(
        _ command: ListAction,
        refusing: Bool,
        atConfirm: (HarnessWindow) throws -> Void = { _ in },
        beforeCommand: (HarnessWindow) throws -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow { fake in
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
                try beforeCommand(run)
                try await confirm(command, in: run)
                try atConfirm(run)
                try await run.settled("the command to be sent") {
                    run.window.attachedSheet == nil
                        && run.calls(listActionCall).count == 1
                }
                try await body(run)
            }
        }
    }

    /// Runs `command` from the menu of the folder's row and confirms it.
    private static func confirm(
        _ command: ListAction,
        in run: HarnessWindow
    ) async throws {
        try run.rightClick(row: 0, in: ImportListFixture.table(in: run))
        try await OpenMenu.choose(command.action.rowLabel)
        let alert = try await run.openSheet()
        HostedInput.press(
            try run.button(command.action.label(count: 1), of: alert)
        )
    }

    /// Lists the fixture's folder alone, on a row that offers `action`.
    private static func offer(
        _ action: BridgeCandidateAction,
        in fake: FakeImport
    ) {
        let rows = [
            ImportListFixture.item(
                ImportPaneFixture.title,
                offers: [.fixture(action, count: 1, enabled: true)]
            )
        ]
        fake.list.fixture.change {
            $0 = ImportPaneFixture.fixture(rows: rows)
        }
    }
}
