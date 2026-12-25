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

/// *Import* pressed while core has yet to answer a write of the folder that a
/// command or a drop made. Spec §3.6.
extension ImportPaneLookupTests {
    /// A write of the pane, as the person makes it.
    enum PendingWrite: CaseIterable {
        case sheetPlace, sheetAudio, droppedCover
        case unlink, clearMetadata, resetToFileMetadata
        case pickedPressing, keptOwnDraft

        var call: String {
            switch self {
            case .sheetPlace: "import.setSheetPlace"
            case .sheetAudio: "import.setSheetBinding"
            case .droppedCover: "import.setCandidateCover"
            case .unlink: "import.unlinkCandidateRelease"
            case .clearMetadata: "import.clearCandidateMetadata"
            case .resetToFileMetadata: "import.readCandidateFileTags"
            case .pickedPressing: "import.selectCandidateRelease"
            case .keptOwnDraft: "import.keepCandidateDraft"
            }
        }

        /// The work of an *Import* pressed before core answers the write.
        fileprivate var importBudget: ImportPaneInteraction {
            switch self {
            case .sheetPlace, .sheetAudio, .droppedCover, .unlink,
                .clearMetadata:
                .importOverPendingWrite
            case .resetToFileMetadata: .importOverPendingReset
            case .pickedPressing, .keptOwnDraft: .importOverPendingPick
            }
        }

        /// The work of an *Import* pressed before core refuses the write.
        fileprivate var refusalBudget: ImportPaneInteraction {
            switch self {
            case .sheetPlace, .sheetAudio, .droppedCover, .clearMetadata,
                .pickedPressing:
                .refuseImportOverPendingWrite
            case .unlink, .keptOwnDraft: .refuseImportOverPendingCommand
            case .resetToFileMetadata: .refuseImportOverPendingReset
            }
        }

        /// The command whose failure core states on the pane, where core
        /// stores why it refused the write. An alert says why it refused
        /// each of the others.
        var paneCommand: BridgePaneCommand? {
            switch self {
            case .sheetPlace, .sheetAudio, .droppedCover, .clearMetadata,
                .pickedPressing:
                nil
            case .unlink: .unlink
            case .resetToFileMetadata: .readFileTags
            case .keptOwnDraft: .keepOwnDraft
            }
        }

        var refusalShowsAnAlert: Bool { paneCommand == nil }

        /// The folder as the pane opens it for the write.
        @MainActor
        fileprivate var candidate: FakeImportCandidates.Candidate {
            var candidate = ImportPaneLookupTests.candidateWithAnUnboundSheet
            // A folder that waits on the person offers to keep its draft.
            if self == .keptOwnDraft {
                candidate.head.live.needsYou = .notFound
            }
            return candidate
        }

        @MainActor
        fileprivate func press(in run: HarnessWindow) async throws {
            switch self {
            case .sheetPlace:
                try await run.choose(
                    "Disc 2",
                    fromMenuAt: run.middle(
                        of: "Side or disc",
                        as: .popUpButton
                    )
                )
            case .sheetAudio:
                try await run.choose(
                    MappingFixtures.containerId,
                    fromMenuAt: run.middle(of: "Audio file", as: .popUpButton)
                )
            case .droppedCover:
                try drop(
                    "cover.jpg",
                    on: try run.control("Change cover"),
                    in: run.window
                )
            case .unlink:
                try HostedInput.press(run.control("Unlink"), in: run.window)
            case .clearMetadata:
                try await Self.confirmMetadata("Clear metadata", in: run)
            case .resetToFileMetadata:
                try await Self.confirmMetadata(
                    "Reset to file metadata",
                    in: run
                )
            case .pickedPressing:
                try await ImportPaneLookupTests.listReleases(in: run)
                try HostedInput.click(
                    try ImportPaneLookupTests.pressing("6006-2", in: run),
                    in: run.window
                )
                try await goBack(in: run)
            case .keptOwnDraft:
                try HostedInput.click(
                    try run.control("Automatic"),
                    in: run.window
                )
                try await run.settled("Find online to open") {
                    run.calls("import.subscribeCandidateRuntime").count == 1
                }
                run.app.handle.fakeImport.candidateSearch.owe(
                    runtime: .init(
                        identifyState: .state(
                            state: .manualOnly(trackCount: 9, run: nil)
                        ),
                        hasGroups: false
                    ),
                    of: ImportPaneFixture.key
                )
                try await run.settled()
                try run.press("Keep my info")
                try await goBack(in: run)
            }
        }

        /// Goes back from Find online to the draft once core has the answer
        /// the person gave there.
        @MainActor
        private func goBack(in run: HarnessWindow) async throws {
            try await run.settled("the answer to be sent") {
                run.calls(call).count == 1
            }
            try run.press("Back")
            try await run.settled()
        }

        /// Chooses `command` in the *Metadata* menu and confirms it.
        @MainActor
        private static func confirmMetadata(
            _ command: String,
            in run: HarnessWindow
        ) async throws {
            try await run.choose(
                command,
                fromMenuAt: run.middle(of: "Metadata", as: .popUpButton)
            )
            let alert = try await run.openSheet()
            HostedInput.press(try run.button(command, of: alert))
            try await run.settled("the question to close") {
                run.window.attachedSheet == nil
            }
        }
    }

    /// A change the person makes after pressing *Import*, while it waits.
    enum LaterChange: CaseIterable {
        /// A title stored with Return.
        case typedTitle
        /// A title still in the field, which core gets when *Import* asks.
        case unsentTitle
        case unlink, sheetAudio

        static let title = "Edited Album Title"

        var call: String {
            switch self {
            case .typedTitle, .unsentTitle: "import.setCandidateEditField"
            case .unlink: PendingWrite.unlink.call
            case .sheetAudio: PendingWrite.sheetAudio.call
            }
        }

        /// The work of the answers that end with the import.
        fileprivate var importBudget: ImportPaneInteraction {
            switch self {
            case .typedTitle: .importAfterLaterTitle
            case .unsentTitle: .importAfterUnsentTitle
            case .unlink, .sheetAudio: .importAfterLaterCommand
            }
        }

        /// The work of the answers that end with core's refusal.
        fileprivate var refusalBudget: ImportPaneInteraction {
            switch self {
            case .typedTitle, .unsentTitle: .refuseImportOverLaterTitle
            case .unlink: .refuseImportOverLaterUnlink
            case .sheetAudio: .refuseImportOverLaterSheet
            }
        }

        @MainActor
        fileprivate func make(in run: HarnessWindow) async throws {
            switch self {
            case .typedTitle:
                try await ImportPaneFixture.typeAlbumTitle(Self.title, in: run)
                try HostedInput.keyDown(.return, in: run.window)
            case .unsentTitle:
                try await ImportPaneFixture.typeAlbumTitle(Self.title, in: run)
            case .unlink:
                try await PendingWrite.unlink.press(in: run)
            case .sheetAudio:
                try await PendingWrite.sheetAudio.press(in: run)
            }
            try await run.settled()
        }
    }

    /// Presses *Import* while core holds a sheet's place, makes `change`, and
    /// hands on the answer to the sheet's place, so that only `change` is
    /// unanswered. Then runs `body`.
    private static func withLaterChange(
        _ change: LaterChange,
        refusing: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let first = PendingWrite.sheetPlace
        try await openInMainWindow(candidate: first.candidate) { fake in
            answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: refusing ? change : nil
            )
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: first.call)
                run.app.line.hold(call: change.call)
                try await first.press(in: run)
                try await run.settled("the sheet's place to be sent") {
                    run.calls(first.call).count == 1
                }
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                try await change.make(in: run)
                #expect(run.app.line.handOnHeld(call: first.call))
                try await run.settled("the later change to be sent") {
                    run.calls(change.call).count == 1
                }
                #expect(run.calls("import.startImport").isEmpty)
                try await body(run)
            }
        }
    }

    @Test(
        "Import waits for a change the person makes while it waits",
        arguments: LaterChange.allCases
    )
    func anImportWaitsForALaterChange(_ change: LaterChange) async throws {
        try await Self.withLaterChange(change) { run in
            let over = try await run.overBudget(
                .importPane(change.importBudget),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: change.call))
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Import starts nothing when core refuses a change made after the press",
        arguments: LaterChange.allCases
    )
    func anImportAfterARefusedLaterChangeSendsNothing(
        _ change: LaterChange
    ) async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        let paneLine = BridgePaneFailure(
            command: .unlink,
            error: ImportPaneFixture.titleRefusal
        )
        .displayError?
        .line
        let stated =
            change == .unlink ? try #require(paneLine) : refusal.line
        try await Self.withLaterChange(change, refusing: true) { run in
            let over = try await run.overBudget(
                .importPane(change.refusalBudget),
                settling: "the refusal to show",
                until: {
                    change == .unlink
                        ? (try? run.windowWords())?
                            .contains { $0.contains(stated) } == true
                        : run.window.attachedSheet != nil
                }
            ) {
                #expect(run.app.line.handOnHeld(call: change.call))
            }
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            if change != .unlink {
                let alert = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains(stated) }
                )
                try await Self.dismissAlert(in: run)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A selection's Import waits for a change made while it waits, over the rows selected at the press"
    )
    func aSelectionImportWaitsForALaterChange() async throws {
        let first = PendingWrite.sheetPlace
        let later = PendingWrite.sheetAudio
        let action = "importList.runSelectionAction"
        let keys = [ImportPaneFixture.key, Self.secondKey]
        try await Self.openInMainWindow(candidate: first.candidate) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            Self.addSecondFolder(to: fake)
            fake.list.allKeys.change { $0 = { _ in keys } }
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: first.call)
                run.app.line.hold(call: later.call)
                try await first.press(in: run)
                try await run.settled("the sheet's place to be sent") {
                    run.calls(first.call).count == 1
                }
                let table = try ImportListFixture.table(in: run)
                try #require(HostedInput.focus(table, in: run.window))
                try run.key(.a, modifiers: .command)
                try await run.settled("the two rows to be selected") {
                    table.selectedRowIndexes == [0, 1]
                }
                try HostedInput.click(
                    try run.control("Import 2"),
                    in: run.window
                )
                try await run.settled()
                // Back to the first folder's pane, where the person makes
                // another change while the selection's Import waits.
                try HostedInput.click(
                    row: 1,
                    in: table,
                    modifiers: .command
                )
                try await run.settled("the first folder's pane to show") {
                    (try? run.control("Audio file", as: .popUpButton)) != nil
                }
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
                let chosen = keys.map { $0.base64EncodedString() }
                #expect(
                    run.calls(action).first?.hasSuffix(", import, \(chosen)")
                        == true,
                    "\(run.calls(action))"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Import follows a pick made while it waits for one")
    func anImportFollowsAPickMadeWhileItWaits() async throws {
        let pick = PendingWrite.pickedPressing
        try await Self.openInMainWindow(candidate: pick.candidate) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            // A picker with no linked release offers to find one.
            Self.offerUnlinkedCovers(in: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: pick.call)
                try await pick.press(in: run)
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                let picker = try await Self.openPicker(in: run)
                try run.press(
                    run.listedControl(named: "Find release…", in: picker)
                )
                try await run.settled("Find online to open") {
                    run.window.attachedSheet == nil
                        && (try? run.control("Artist", as: .textField)) != nil
                }
                try HostedInput.click(
                    try run.control("Artist", as: .textField),
                    in: run.window
                )
                try await run.settled("the artist field to take the keys") {
                    run.isEditingText
                }
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the search to list its releases") {
                    (try? Self.pressing("AL-1234", in: run)) != nil
                }
                try HostedInput.click(
                    try Self.pressing("AL-1234", in: run),
                    in: run.window
                )
                try await run.settled()
                try run.press("Back")
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: pick.call))
                try await run.settled("the second pick to be sent") {
                    run.calls(pick.call).count == 2
                }
                #expect(run.calls("import.startImport").isEmpty)
                let over = try await run.overBudget(
                    .importPane(.importOverPendingPick),
                    settling: "the import to be asked for",
                    until: { run.calls("import.startImport").count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: pick.call))
                }
                try await run.settled()
                #expect(
                    try run.lists(ImportPaneFixture.importStep.localizedText)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A fake whose folder has no release linked and no picture for its
    /// picker to offer.
    private nonisolated static func offerUnlinkedCovers(in fake: FakeImport) {
        fake.candidates.gallery.change {
            $0 = { _, _ in
                BridgeCoverGallery(
                    fetch: .unlinked,
                    groups: [],
                    showsStrip: false,
                    shown: nil
                )
            }
        }
    }

    /// Drops the folder's image `fileId` on `target`, as a drag from the
    /// pane's gallery does.
    private static func drop(
        _ fileId: String,
        on target: AccessibilityTree.Node,
        in window: NSWindow
    ) throws {
        let drag = FakeDrag(
            payload: fileId,
            type: .string,
            operations: [.copy, .generic],
            at: HostedInput.point(of: target, in: window, xOffset: 0)
        )
        let content = try #require(window.contentView)
        let destination = try #require(
            SnapshotTestSupport.descendants(of: content)
                .last { view in
                    !view.registeredDraggedTypes.isEmpty
                        && view.bounds.contains(
                            view.convert(drag.draggingLocation, from: nil)
                        )
                },
            "no view under the cover takes a drop"
        )
        try #require(destination.draggingEntered(drag) != [])
        #expect(destination.prepareForDragOperation(drag))
        #expect(destination.performDragOperation(drag))
        destination.concludeDragOperation(drag)
    }

    @Test(
        "Import waits for a write core has yet to answer",
        arguments: PendingWrite.allCases
    )
    func anImportWaitsForAPendingWrite(_ write: PendingWrite) async throws {
        try await Self.withPendingWrite(write) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(write.importBudget),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(run.calls("import.startImport").isEmpty)
                #expect(run.app.line.handOnHeld(call: write.call))
            }
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Import starts nothing when core refuses a write before it",
        arguments: PendingWrite.allCases
    )
    func anImportAfterARefusedWriteSendsNothing(
        _ write: PendingWrite
    ) async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        let stated =
            write.paneCommand.flatMap {
                BridgePaneFailure(
                    command: $0,
                    error: ImportPaneFixture.titleRefusal
                )
                .displayError?
                .line
            } ?? refusal.line
        try await Self.withPendingWrite(write, refusing: true) { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(write.refusalBudget),
                settling: "the refusal to show",
                until: {
                    write.refusalShowsAnAlert
                        ? run.window.attachedSheet != nil
                        : (try? run.windowWords())?
                            .contains { $0.contains(stated) } == true
                }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: write.call))
            }
            #expect(run.calls("import.startImport").isEmpty)
            if write.refusalShowsAnAlert {
                let alert = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains(stated) }
                )
                try await Self.dismissAlert(in: run)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A pick that fails after the person left its list says why")
    func aPickFailingOffItsListSaysWhy() async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withPendingWrite(.pickedPressing, refusing: true) {
            run in
            let unlink = try run.control("Unlink")
            let over = try await run.overBudget(
                .importPane(.refuseUnlinkOverPendingPick),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try HostedInput.press(unlink, in: run.window)
                try await run.settled()
                #expect(
                    run.app.line.handOnHeld(
                        call: PendingWrite.pickedPressing.call
                    )
                )
            }
            let alert = try #require(run.window.attachedSheet)
            #expect(
                try run.alertWords(in: alert)
                    .contains { $0.contains(refusal.line) }
            )
            #expect(run.calls(PendingWrite.unlink.call).isEmpty)
            try await Self.dismissAlert(in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import waits for the pick that replaced a refused one")
    func anImportWaitsForThePickThatReplacedARefusedOne() async throws {
        let call = PendingWrite.pickedPressing.call
        try await Self.openInMainWindow { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            fake.candidates.write.change {
                $0 = { command, candidate in
                    var after = candidate
                    switch command {
                    case .selectRelease(let link)
                    where link.record.key == "rel-aaa":
                        throw ImportPaneFixture.titleRefusal
                    case .selectRelease:
                        break
                    case .startImport:
                        after.head.importStatus = .importing(
                            step: ImportPaneFixture.importStep
                        )
                    default:
                        throw ImportPaneFixture.unexpected(command)
                    }
                    return after
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.listReleases(in: run)
                run.app.line.hold(call: call)
                try HostedInput.click(
                    try Self.pressing("6006-2", in: run),
                    in: run.window
                )
                try await run.settled("the first pick to be sent") {
                    run.calls(call).count == 1
                }
                try HostedInput.click(
                    try Self.pressing("AL-1234", in: run),
                    in: run.window
                )
                try await run.settled()
                try run.press("Back")
                try await run.settled()
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(run.app.line.handOnHeld(call: call))
                try await run.settled("the second pick to be sent") {
                    run.calls(call).count == 2
                }
                #expect(run.calls("import.startImport").isEmpty)
                let over = try await run.overBudget(
                    .importPane(.importOverPendingPick),
                    settling: "the import to be asked for",
                    until: { run.calls("import.startImport").count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: call))
                }
                try await run.settled()
                #expect(
                    try run.lists(ImportPaneFixture.importStep.localizedText)
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Import does not wait for another folder's write, nor its refusal")
    func anImportIgnoresAnotherFoldersWrite() async throws {
        try await Self.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            fake.candidates.paneOutcome.change { $0 = .failed }
            Self.addSecondFolder(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: PendingWrite.unlink.call)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(PendingWrite.unlink.call).count == 1
                }
                try HostedInput.click(
                    row: 1,
                    in: try ImportListFixture.table(in: run)
                )
                try await run.settled("the other folder's pane to show") {
                    run.calls("importCandidateLeftOut.setId").last
                        == Self.secondKey.base64EncodedString()
                }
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
        let skip = "importList.runSelectionAction"
        try await Self.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            fake.candidates.paneOutcome.change { $0 = .failed }
            Self.addSecondFolder(to: fake)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: unlink)
                try await PendingWrite.unlink.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(unlink).count == 1
                }
                let table = try ImportListFixture.table(in: run)
                let row = table.rect(ofRow: 1)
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
                try await OpenMenu.choose("Skip")
                try await run.settled("the other folder to be skipped") {
                    run.calls(skip).count == 1
                }
                #expect(run.app.line.handOnHeld(call: unlink))
            }
        }
    }

    @Test("A title typed after Clear metadata is confirmed is written after it")
    func aTitleTypedAfterACommandIsWrittenAfterIt() async throws {
        try await Self.withPendingWrite(.sheetPlace) { run in
            try await PendingWrite.clearMetadata.press(in: run)
            try await ImportPaneFixture.typeAlbumTitle(
                "Edited Album Title",
                in: run
            )
            try HostedInput.keyDown(.return, in: run.window)
            try await run.settled()
            let over = try await run.overBudget(
                .importPane(.writeTitleAfterClearMetadata),
                settling: "both writes to be sent",
                until: {
                    run.calls("import.setCandidateEditField").count == 1
                        && run.calls("import.clearCandidateMetadata").count
                            == 1
                }
            ) {
                #expect(
                    run.app.line.handOnHeld(
                        call: PendingWrite.sheetPlace.call
                    )
                )
            }
            try await run.settled()
            #expect(
                try Self.field(
                    "Album title",
                    shows: "Edited Album Title",
                    in: run
                )
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(
                Self.writesSent(in: run) == [
                    "import.setSheetPlace",
                    "import.clearCandidateMetadata",
                    "import.setCandidateEditField",
                ]
            )
        }
    }

    @Test("Unlink is written after the title typed before it")
    func aCommandIsWrittenAfterTheTitleTypedBeforeIt() async throws {
        try await Self.openInMainWindow(
            candidate: Self.candidateWithAnUnboundSheet
        ) { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneFixture.typeAlbumTitle(
                    "Edited Album Title",
                    in: run
                )
                run.app.line.hold(call: "import.setCandidateEditField")
                try HostedInput.press(run.control("Unlink"), in: run.window)
                try await run.settled("the title to be sent") {
                    run.calls("import.setCandidateEditField").count == 1
                }
                #expect(run.calls(PendingWrite.unlink.call).isEmpty)
                let over = try await run.overBudget(
                    .importPane(.writeUnlinkAfterTitle),
                    settling: "Unlink to be sent",
                    until: {
                        run.calls(PendingWrite.unlink.call).count == 1
                    }
                ) {
                    #expect(
                        run.app.line.handOnHeld(
                            call: "import.setCandidateEditField"
                        )
                    )
                }
                try await run.settled()
                #expect(
                    try Self.field(
                        "Album title",
                        shows: "Edited Album Title",
                        in: run
                    )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    private nonisolated static let secondTitle = "Release 02"
    private nonisolated static let secondKey = ImportListFixture.key(
        for: secondTitle
    )

    /// Lists a second folder under the fixture's, each row of which selects its
    /// own folder.
    private static func addSecondFolder(to fake: FakeImport) {
        var second = ImportListFixture.item(secondTitle)
        if case .candidate(let stableKey, var row, let group) = second {
            row.live.offers = [.fixture(.skip, count: 1, enabled: true)]
            second = .candidate(stableKey: stableKey, row: row, group: group)
        }
        let rows = [ImportListFixture.item(ImportPaneFixture.title), second]
        fake.list.fixture.change {
            $0 = ImportPaneFixture.fixture(rows: rows)
        }
        fake.list.selectionSummary.change {
            $0 = { keys in
                guard keys.count > 1 else {
                    return .init(
                        count: 1,
                        single: .candidate(key: keys[0]),
                        offers: []
                    )
                }
                return .init(
                    count: UInt64(keys.count),
                    single: nil,
                    offers: [
                        .fixture(
                            .import,
                            count: UInt64(keys.count),
                            enabled: true
                        )
                    ]
                )
            }
        }
        fake.candidates.candidates.change {
            $0[secondKey] = .init(
                MappingFixtures.reads(
                    mapping: nil,
                    candidateKey: secondKey,
                    folderName: secondTitle
                )
            )
        }
    }

    /// The pane's writes of the folder, in the order core was sent them.
    private static func writesSent(in run: HarnessWindow) -> [String] {
        let writes = [
            "import.setSheetPlace", "import.clearCandidateMetadata",
            "import.setCandidateEditField",
        ]
        return run.app.line.calls.all.map(\.name).filter(writes.contains)
    }

    /// Makes `write`, then runs `body` with core's answer to it held.
    private static func withPendingWrite(
        _ write: PendingWrite,
        refusing: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await openInMainWindow(candidate: write.candidate) { fake in
            answerPendingWrites(on: fake, refusing: refusing)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write.call)
                try await write.press(in: run)
                try await run.settled("the write to be sent") {
                    run.calls(write.call).count == 1
                }
                try await body(run)
            }
        }
    }

    /// The fixture's folder with a CUE sheet that no audio is bound to.
    fileprivate static var candidateWithAnUnboundSheet:
        FakeImportCandidates.Candidate
    {
        .init(
            MappingFixtures.reads(
                mapping: MappingFixtures.unboundSheetTable,
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
    }

    /// Core's answers to the pane's searches and writes and to the import. A
    /// write leaves the candidate as it was. When `refusing`, it throws, or
    /// stores on the candidate why core refused it.
    private static func answerPendingWrites(
        on fake: FakeImport,
        refusing: Bool,
        refusingLater later: LaterChange? = nil
    ) {
        answerSearch(fake)
        if refusing || later == .unlink {
            fake.candidates.paneOutcome.change { $0 = .failed }
        }
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .setSheetBinding where later == .sheetAudio:
                    throw ImportPaneFixture.titleRefusal
                case .setEditField
                where later == .typedTitle || later == .unsentTitle:
                    throw ImportPaneFixture.titleRefusal
                case .unlinkRelease where later == .unlink:
                    store(.unlink, on: &after)
                case .setSheetPlace, .setSheetBinding, .setCover,
                    .clearMetadata, .selectRelease:
                    if refusing { throw ImportPaneFixture.titleRefusal }
                case .unlinkRelease:
                    if refusing { store(.unlink, on: &after) }
                case .readFileTags:
                    if refusing { store(.readFileTags, on: &after) }
                case .keepOwnDraft:
                    if refusing { store(.keepOwnDraft, on: &after) }
                case .startImport:
                    after.head.importStatus = .importing(
                        step: ImportPaneFixture.importStep
                    )
                case .setEditField(.albumTitle, let value):
                    after.summary?.metadataDraft.albumTitle = value
                default:
                    throw ImportPaneFixture.unexpected(command)
                }
                return after
            }
        }
    }

    /// Stores that core refused `command`, as core does for a command whose
    /// failure the pane states.
    private nonisolated static func store(
        _ command: BridgePaneCommand,
        on candidate: inout FakeImportCandidates.Candidate
    ) {
        candidate.head.stage = .drafting(
            failure: nil,
            paneFailure: .init(
                command: command,
                error: ImportPaneFixture.titleRefusal
            ),
            opensOn: .draft
        )
    }
}
