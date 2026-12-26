import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The list's commands and *Import* over a second folder, while core has yet
/// to answer a write of the first. Spec §3.6.
extension ImportPaneLookupTests {
    private static let selectionCall = "importList.runSelectionAction"
    private static let oneFolderNotChanged =
        "bae could not save a change in one of the selected folders"

    /// `keys` as a call records them.
    private static func recorded(_ keys: [Data]) -> String {
        "\(keys.map { $0.base64EncodedString() })"
    }

    @Test(
        "A selection's Import waits for a change made while it waits, over the rows selected at the press"
    )
    func aSelectionImportWaitsForALaterChange() async throws {
        let first = PendingWrite.sheetPlace
        let later = PendingWrite.sheetAudio
        let action = Self.selectionCall
        try await ImportPaneFixture.openInMainWindow(candidate: first.candidate)
        { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
            let list = fake.list
            let importing = Self.bothImporting
            list.selectionAction.change {
                $0 = { request, _, _ in
                    list.publish(importing, for: request)
                    return []
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: first.call)
                run.app.line.hold(call: later.call)
                try await first.press(in: run)
                try await run.settled("the sheet's place to be sent") {
                    run.calls(first.call).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Import 2"),
                    in: run.window
                )
                try await run.settled()
                // Back to the first folder's pane, where the person makes
                // another change while the selection's Import waits.
                try await Self.showFirstFolderAlone(of: table, in: run)
                try await later.press(in: run)
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: first.call))
                try await run.settled("the later change to be sent") {
                    run.calls(later.call).count == 1
                }
                #expect(run.calls(action).isEmpty)
                let over = try await run.overBudget(
                    .importPane(.importSelectionAfterLaterChange),
                    settling: "the selection's import to be asked for",
                    until: { run.calls(action).count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: later.call))
                }
                try await run.settled()
                #expect(
                    run.calls(action).first?
                        .hasSuffix(
                            ", import, \(Self.recorded(Self.bothKeys))"
                        ) == true,
                    "\(run.calls(action))"
                )
                #expect(
                    try run.lists(ImportPaneFixture.importStep.localizedText)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A selection's Import that a refused Unlink stops shows its folder")
    func aRefusedChangeShowsItsFolder() async throws {
        let unlink = PendingWrite.unlink.call
        let stated = try #require(
            BridgePaneFailure(
                command: .unlink,
                error: ImportPaneFixture.titleRefusal
            )
            .displayError?
            .line
        )
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .unlink
            )
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Import 2"),
                    in: run.window
                )
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.refuseSelectionImportOverPendingUnlink),
                    settling: "the refused folder's pane to state why",
                    until: {
                        (try? run.windowWords())?
                            .contains { $0.contains(stated) } == true
                    }
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                try await run.settled()
                #expect(table.selectedRowIndexes == [0])
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A list's command does nothing when core refuses the text of another folder's focused field",
        arguments: [BridgeCandidateAction.skip, .import]
    )
    func aRefusedFieldStopsAnotherFoldersCommand(
        _ action: BridgeCandidateAction
    ) async throws {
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
            ImportPaneFixture.addSecondFolder(to: fake, offering: action)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                let title = LaterChange.typedTitle.call
                run.app.line.hold(call: title)
                try await ImportPaneFixture.typeAlbumTitle(
                    LaterChange.title,
                    in: run
                )
                try run.rightClick(row: 1, in: ImportListFixture.table(in: run))
                try await OpenMenu.choose(action.rowLabel)
                try await run.settled("the title to be sent") {
                    run.calls(title).count == 1
                }
                let over = try await run.overBudget(
                    .importPane(.refuseListCommandOverTypedTitle),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: title))
                }
                try await run.settled()
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(try run.lists(ImportPaneFixture.secondTitle))
                try await run.closeAlert(saying: refusal.line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A selection's Import sends nothing behind a list's command that another folder's refused field stopped"
    )
    func anImportAfterAStoppedListCommandSendsNothing() async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        let command = BridgeCandidateAction.clearMetadata
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .typedTitle
            )
            ImportPaneFixture.addSecondFolder(to: fake, offering: command)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                let title = LaterChange.typedTitle.call
                run.app.line.hold(call: title)
                try await ImportPaneFixture.typeAlbumTitle(
                    LaterChange.title,
                    in: run
                )
                try run.rightClick(row: 1, in: ImportListFixture.table(in: run))
                try await OpenMenu.choose(command.rowLabel)
                let question = try await run.openSheet()
                HostedInput.press(
                    try run.button(command.label(count: 1), of: question)
                )
                try await run.settled("the title to be sent") {
                    run.window.attachedSheet == nil
                        && run.calls(title).count == 1
                }
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.refuseImportOverStoppedListCommand),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: title))
                }
                try await run.settled()
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(run.calls("import.startImport").isEmpty)
                try await run.closeAlert(saying: refusal.line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A selection's Clear metadata that one folder's refused Unlink stops says that no folder changed, and the other folder's Import sends nothing"
    )
    func aStoppedSelectionCommandSaysSo() async throws {
        let command = BridgeCandidateAction.clearMetadata
        let unlink = PendingWrite.unlink.call
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .unlink
            )
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: command,
                candidate: ImportPaneFixture.secondFolder(
                    mapping: MappingFixtures.unboundSheetTable
                )
            )
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try await Self.clearBothFolders(in: run)
                try await Self.importOtherFolder(of: table, in: run)
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.refuseImportOverStoppedSelectionCommand),
                    settling: "the alert to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                try await run.settled()
                #expect(table.selectedRowIndexes == [0])
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(run.calls("import.startImport").isEmpty)
                try await run.closeAlert(saying: Self.oneFolderNotChanged)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A selection's Import that refused Unlinks of two folders stop selects both and says so"
    )
    func refusedChangesToTwoFoldersShowBoth() async throws {
        let unlink = PendingWrite.unlink.call
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .unlink
            )
            ImportPaneFixture.addSecondFolder(
                to: fake,
                candidate: ImportPaneFixture.secondFolder(
                    mapping: MappingFixtures.unboundSheetTable
                )
            )
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                let table = try await Self.unlinkBothFolders(in: run)
                try HostedInput.click(
                    try run.control("Import 2"),
                    in: run.window
                )
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.refuseSelectionImportOverTwoUnlinks),
                    settling: "the alert to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                    try await run.settled()
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                try await run.settled()
                #expect(table.selectedRowIndexes == [0, 1])
                #expect(run.calls(Self.selectionCall).isEmpty)
                try await run.closeAlert(
                    saying:
                        "bae could not save a change in each of the selected folders"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A cancelled selection's Skip leaves the rows selected")
    func aCancelledSkipLeavesTheSelection() async throws {
        let unlink = PendingWrite.unlink.call
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .unlink
            )
            ImportPaneFixture.addSecondFolder(to: fake, offeringBoth: .skip)
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Skip selected 2"),
                    in: run.window
                )
                try await run.settled()
                try HostedInput.press(
                    try run.control("Cancel"),
                    in: run.window
                )
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.cancelSelectionSkipOverUnlink)
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                #expect(table.selectedRowIndexes == [0, 1])
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "A cancelled selection's Clear metadata lets the pane's Clear metadata behind it reach core"
    )
    func aCancelledClearCountsAsNoRefusal() async throws {
        let clear = PendingWrite.clearMetadata
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: .clearMetadata
            )
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: Self.selectionCall)
                let table = try await Self.selectBothRows(in: run)
                try await Self.clearBothFolders(in: run)
                try await run.settled("the clear to be sent") {
                    run.calls(Self.selectionCall).count == 1
                }
                try await Self.showFirstFolderAlone(of: table, in: run)
                try await clear.press(in: run)
                try await run.settled()
                #expect(run.calls(clear.call).isEmpty)
                _ = try await Self.selectBothRows(in: run)
                let over = try await run.overBudget(
                    .importPane(.cancelSelectionClearBeforePaneClear),
                    settling: "the pane's clear to be sent",
                    until: { run.calls(clear.call).count == 1 }
                ) {
                    try HostedInput.press(
                        try run.control("Cancel"),
                        in: run.window
                    )
                }
                try await run.settled()
                #expect(run.calls(clear.call) == [ImportPaneFixture.encodedKey])
                #expect(run.window.attachedSheet == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "The other folder's Import behind a selection's Clear metadata that a refused title stops sends nothing, and the refused folder is selected"
    )
    func anImportOfTheOtherFolderSendsNothingBehindAStoppedClear()
        async throws
    {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        let title = LaterChange.typedTitle.call
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .typedTitle
            )
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: .clearMetadata
            )
            fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: title)
                try await ImportPaneFixture.typeAlbumTitle(
                    LaterChange.title,
                    in: run
                )
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls(title).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try await Self.clearBothFolders(in: run)
                try await Self.importOtherFolder(of: table, in: run)
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.refuseImportOverStoppedSelectionTitle),
                    settling: "the alert to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: title))
                }
                try await run.settled()
                #expect(table.selectedRowIndexes == [0])
                #expect(run.calls(Self.selectionCall).isEmpty)
                #expect(run.calls("import.startImport").isEmpty)
                try await run.closeAlert(saying: refusal.line)
                try await run.settled("the command's alert to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(saying: Self.oneFolderNotChanged)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Combine takes the rows selected when it was pressed")
    func combineTakesTheRowsSelectedAtThePress() async throws {
        let unlink = PendingWrite.unlink.call
        let combine = "importList.combineSelection"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            Self.offerCombine(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                run.app.line.hold(call: combine)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Combine as one release 2"),
                    in: run.window
                )
                try await run.settled()
                // The second row alone, while Combine waits.
                try HostedInput.click(row: 1, in: table)
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.combineAfterPendingUnlink),
                    settling: "the rows to be combined",
                    until: { run.calls(combine).count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                #expect(run.app.line.handOnHeld(call: combine))
                try await run.settled()
                #expect(
                    run.calls(combine).first?
                        .hasSuffix(
                            ", \(Self.recorded(Self.bothKeys))"
                        ) == true,
                    "\(run.calls(combine))"
                )
                #expect(try !run.lists(ImportPaneFixture.secondTitle))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A second press of Combine starts no run")
    func aSecondPressOfCombineStartsNoRun() async throws {
        let combine = "importList.combineSelection"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.offerCombine(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: combine)
                let table = try await Self.selectBothRows(in: run)
                let button = try run.control("Combine as one release 2")
                try HostedInput.click(button, in: run.window)
                try await run.settled("core to be asked to combine") {
                    run.calls(combine).count == 1
                }
                let over = try await run.overBudget(
                    .importPane(.pressCombineAgain)
                ) {
                    try HostedInput.click(button, in: run.window)
                }
                #expect(run.calls(combine).count == 1, "\(run.calls(combine))")
                // *Cancel* keeps to the card's right edge, which is one
                // padding beyond its rows.
                let cancel = try run.control("Cancel")
                #expect(
                    run.frame(of: cancel).maxX
                        == run.frame(of: button).maxX + ThemeSpace.section
                )
                #expect(run.app.line.handOnHeld(call: combine))
                try await run.settled()
                #expect(table.selectedRowIndexes == [0])
                #expect(try !run.lists(ImportPaneFixture.secondTitle))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel ends a Combine and leaves the selection")
    func cancelEndsACombine() async throws {
        let combine = "importList.combineSelection"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.offerCombine(on: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: combine)
                let table = try await Self.selectBothRows(in: run)
                try HostedInput.click(
                    try run.control("Combine as one release 2"),
                    in: run.window
                )
                try await run.settled("core to be asked to combine") {
                    run.calls(combine).count == 1
                }
                let over = try await run.overBudget(
                    .importPane(.cancelCombine)
                ) {
                    try HostedInput.click(
                        try run.control("Cancel"),
                        in: run.window
                    )
                }
                #expect(!run.app.line.handOnHeld(call: combine))
                #expect(table.selectedRowIndexes == [0, 1])
                #expect(run.window.attachedSheet == nil)
                #expect(try !run.nodes().flatMap(run.names).contains("Cancel"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Lists a second folder, offers *Combine as one release* over both, and
    /// has core answer it with the fixture's folder alone on the list.
    private static func offerCombine(on fake: FakeImport) {
        ImportPaneFixture.addSecondFolder(to: fake, offeringBoth: .combine)
        fake.list.allKeys.change { $0 = { _ in Self.bothKeys } }
        let list = fake.list
        let combined = ImportPaneFixture.fixture(
            rows: [ImportListFixture.item(ImportPaneFixture.title)]
        )
        let left = Self.firstAlone
        list.combination.change {
            $0 = { _ in
                list.fixture.change { $0 = combined }
                for request in list.countRequests.all.suffix(1) {
                    list.publish(left, for: request)
                }
                return ImportPaneFixture.key
            }
        }
    }

    @Test("Keep as separate releases takes the release shown at the press")
    func separateTakesTheReleaseSelectedAtThePress() async throws {
        let unlink = PendingWrite.unlink.call
        let separate = "importList.separateSelection"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.combinedCandidate
        ) {
            fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.list.separation.change {
                $0 = { _ in [ImportPaneFixture.key] }
            }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                run.app.line.hold(call: separate)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try ImportListFixture.table(in: run)
                try HostedInput.press(
                    try run.control(BridgeCandidateAction.separate.rowLabel),
                    in: run.window
                )
                try await run.settled()
                // The other folder, while the separation waits.
                try HostedInput.click(row: 1, in: table)
                try await run.settled()
                let over = try await run.overBudget(
                    .importPane(.separateAfterPendingUnlink),
                    settling: "the release to be separated",
                    until: { run.calls(separate).count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: unlink))
                }
                #expect(run.app.line.handOnHeld(call: separate))
                try await run.settled()
                #expect(
                    run.calls(separate).first?
                        .hasSuffix(
                            ", \(Self.recorded([ImportPaneFixture.key]))"
                        ) == true,
                    "\(run.calls(separate))"
                )
                #expect(table.selectedRowIndexes == [0])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Keep as separate releases does nothing once another folder is picked"
    )
    func separateDoesNothingOnceAnotherFolderIsPicked() async throws {
        let separate = "importList.separateSelection"
        let summary = "ImportSelectionSubscription"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.combinedCandidate
        ) {
            fake in
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.list.separation.change {
                $0 = { _ in [ImportPaneFixture.key] }
            }
        } _: { run in
            try await run.withKeyFocus {
                let table = try ImportListFixture.table(in: run)
                let button = try run.control(
                    BridgeCandidateAction.separate.rowLabel
                )
                run.app.line.hold(read: summary)
                try HostedInput.click(row: 1, in: table)
                let over = try await run.overBudget(
                    .importPane(.separateAfterFolderLeft)
                ) {
                    try HostedInput.press(button, in: run.window)
                }
                #expect(run.calls(separate).isEmpty, "\(run.calls(separate))")
                #expect(table.selectedRowIndexes == [1])
                #expect(run.app.line.handOn(read: summary))
                try await run.settled()
                let separateButton = try run.enabledControl(
                    of: .button,
                    in: run.window,
                    subject: run.subject
                ) { $0 == BridgeCandidateAction.separate.rowLabel }
                #expect(separateButton == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Keep as separate releases does nothing once another tab is picked"
    )
    func separatingAReleaseNoLongerSelectedCallsNothing() async throws {
        let separate = "importList.separateSelection"
        let summary = "ImportSelectionSubscription"
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.combinedCandidate
        ) {
            fake in
            let found = ImportPaneFixture.answer(
                rows: [ImportListFixture.item(ImportPaneFixture.title)]
            )
            let skipped = ImportPaneFixture.answer(rows: [])
            fake.list.fixture.change {
                $0 = .init(
                    summary: .init(hasWatchedFolders: true, hasGroups: false),
                    entries: [],
                    list: { request in
                        request.view.tab == .skipped ? skipped : found
                    },
                    change: { _, _, selected in
                        .init(opening: .top, left: selected)
                    }
                )
            }
        } _: { run in
            try await run.withKeyFocus {
                let button = try run.control(
                    BridgeCandidateAction.separate.rowLabel
                )
                run.app.line.hold(read: summary)
                try run.press("Skipped, 0", as: .tab)
                try await run.settled("the tab to take the release out") {
                    run.handle.fakeImport.list.selectionWrites.all.last == []
                }
                let over = try await run.overBudget(
                    .importPane(.separateAfterFolderLeft)
                ) {
                    try HostedInput.press(button, in: run.window)
                }
                #expect(run.calls(separate).isEmpty, "\(run.calls(separate))")
                #expect(run.app.line.handOn(read: summary))
                try await run.settled()
                #expect(try run.lists("Select a folder"))
                let separateButton = try run.enabledControl(
                    of: .button,
                    in: run.window,
                    subject: run.subject
                ) { $0 == BridgeCandidateAction.separate.rowLabel }
                #expect(separateButton == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Import does not wait for another folder's write, nor its refusal")
    func anImportIgnoresAnotherFoldersWrite() async throws {
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            fake.candidates.paneOutcome.change { $0 = .failed }
            ImportPaneFixture.addSecondFolder(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: PendingWrite.unlink.call)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(PendingWrite.unlink.call).count == 1
                }
                try await ImportPaneFixture.showSecondFolder(in: run)
                let start = try run.control("Import")
                let over = try await run.overBudget(
                    .importPane(.startImport),
                    settling: "the import to be asked for",
                    until: { run.calls("import.startImport").count == 1 }
                ) {
                    try HostedInput.click(start, in: run.window)
                }
                #expect(
                    run.app.line.handOnHeld(call: PendingWrite.unlink.call)
                )
                try await run.settled()
                #expect(
                    try run.lists(ImportPaneFixture.importStep.localizedText)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Skip on one folder does not wait for another folder's write")
    func aRowActionIgnoresAnotherFoldersWrite() async throws {
        let unlink = PendingWrite.unlink.call
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            fake.candidates.paneOutcome.change { $0 = .failed }
            ImportPaneFixture.addSecondFolder(to: fake, offering: .skip)
            let list = fake.list
            let left = Self.firstAlone
            list.selectionAction.change {
                $0 = { request, _, _ in
                    list.publish(left, for: request)
                    return []
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                run.app.line.hold(call: Self.selectionCall)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try ImportListFixture.table(in: run)
                try run.rightClick(row: 1, in: ImportListFixture.table(in: run))
                try await OpenMenu.choose(BridgeCandidateAction.skip.rowLabel)
                try await run.settled("Skip to be sent") {
                    run.calls(Self.selectionCall).count == 1
                }
                let over = try await run.overBudget(
                    .importPane(.skipOverOtherFoldersWrite),
                    settling: "the other folder to leave the list",
                    until: { table.numberOfRows == 1 }
                ) {
                    #expect(
                        run.app.line.handOnHeld(call: Self.selectionCall)
                    )
                }
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: unlink))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A release combined from two folders, which offers *Keep as separate
    /// releases*.
    private static var combinedCandidate: FakeImportCandidates.Candidate {
        ImportPaneFixture.combined(candidateWithAnUnboundSheet)
    }

    /// The list's answer with the fixture's folder and the second one, both
    /// showing their import's step.
    private static var bothImporting: FakeImportList.Answer {
        ImportPaneFixture.answer(
            rows: [
                ImportListFixture.item(ImportPaneFixture.title),
                ImportListFixture.item(ImportPaneFixture.secondTitle),
            ]
            .map { item in
                guard
                    case .candidate(let stableKey, var row, let group) = item
                else { return item }
                row.live.status = .line(
                    line: .importing(step: ImportPaneFixture.importStep)
                )
                return .candidate(stableKey: stableKey, row: row, group: group)
            }
        )
    }

    /// The list's answer with the fixture's folder alone.
    private static var firstAlone: FakeImportList.Answer {
        ImportPaneFixture.answer(
            rows: [ImportListFixture.item(ImportPaneFixture.title)]
        )
    }
}
