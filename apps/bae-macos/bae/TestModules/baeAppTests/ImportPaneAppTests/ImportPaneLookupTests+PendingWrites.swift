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
        var candidate: FakeImportCandidates.Candidate {
            var candidate = ImportPaneLookupTests.candidateWithAnUnboundSheet
            // A folder that waits on the person offers to keep its draft.
            if self == .keptOwnDraft {
                candidate.head.live.needsYou = .notFound
            }
            return candidate
        }

        @MainActor
        func press(in run: HarnessWindow) async throws {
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
                try FakeDrag.drop(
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
        try await ImportPaneFixture.openInMainWindow(candidate: first.candidate)
        { fake in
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
                try await run.closeAlert(saying: stated)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import follows a pick made while it waits for one")
    func anImportFollowsAPickMadeWhileItWaits() async throws {
        let call = PendingWrite.pickedPressing.call
        try await Self.withSecondPick { run in
            let over = try await run.overBudget(
                .importPane(.importOverPendingPick),
                settling: "the import to be asked for",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: call))
            }
            try await run.settled()
            #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import starts nothing when core refuses a pick made while it waits")
    func anImportWaitsForAPickThatCoreThenRefuses() async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        let call = PendingWrite.pickedPressing.call
        try await Self.withSecondPick(refusing: "rel-bbb") { run in
            let over = try await run.overBudget(
                .importPane(.refuseImportOverPendingWrite),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                #expect(run.app.line.handOnHeld(call: call))
            }
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Picks a pressing, presses *Import* on the draft, and picks another
    /// while core still owes the first. Then runs `body` once core has taken
    /// the first and the second is sent. Core refuses the pick of the release
    /// `refused`.
    private static func withSecondPick(
        refusing refused: String? = nil,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let pick = PendingWrite.pickedPressing
        try await ImportPaneFixture.openInMainWindow(candidate: pick.candidate)
        { fake in
            answerPendingWrites(on: fake, refusing: false)
            if let refused { refusePick(of: refused, on: fake) }
            // A picker with no linked release offers to find one.
            offerUnlinkedCovers(in: fake)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: pick.call)
                try await pick.press(in: run)
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                try await pickFromCoverPicker(in: run)
                #expect(run.app.line.handOnHeld(call: pick.call))
                try await run.settled("the second pick to be sent") {
                    run.calls(pick.call).count == 2
                }
                #expect(run.calls("import.startImport").isEmpty)
                try await body(run)
            }
        }
    }

    /// Lists a search's releases and goes back to the draft.
    private static func searchAndGoBack(in run: HarnessWindow) async throws {
        try await listReleases(in: run)
        try run.press("Back")
        try await run.settled()
    }

    /// Picks a pressing on the Find online that the cover picker's
    /// *Find release…* opens, and goes back to the draft.
    private static func pickFromCoverPicker(
        in run: HarnessWindow
    ) async throws {
        let picker = try await openPicker(in: run)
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
            try pressing("AL-1234", in: run),
            in: run.window
        )
        try await run.settled()
        try run.press("Back")
        try await run.settled()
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

    @Test(
        "Import waits for a write core has yet to answer",
        arguments: PendingWrite.allCases
    )
    func anImportWaitsForAPendingWrite(_ write: PendingWrite) async throws {
        try await Self.withPendingWrite(write) { run in
            try await Self.importOnceAnswered(
                write.call,
                budget: write.importBudget,
                in: run
            )
        }
    }

    /// Presses *Import* while core holds its answer to `call`, hands that
    /// answer on, and checks that the pane shows the import.
    static func importOnceAnswered(
        _ call: String,
        budget: ImportPaneInteraction,
        in run: HarnessWindow
    ) async throws {
        let start = try run.control("Import")
        let imported: @MainActor @Sendable () -> Bool = {
            run.calls("import.startImport").count == 1
        }
        let over = try await run.overBudget(
            .importPane(budget),
            settling: "the import to be asked for",
            until: imported
        ) {
            try HostedInput.click(start, in: run.window)
            try await run.settled()
            #expect(run.calls("import.startImport").isEmpty)
            #expect(run.app.line.handOnHeld(call: call))
        }
        #expect(try run.lists(ImportPaneFixture.importStep.localizedText))
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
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
                try await run.closeAlert(saying: stated)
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
            #expect(run.calls(PendingWrite.unlink.call).isEmpty)
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import waits for the pick that replaced a refused one")
    func anImportWaitsForThePickThatReplacedARefusedOne() async throws {
        let call = PendingWrite.pickedPressing.call
        try await ImportPaneFixture.openInMainWindow { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            Self.refusePick(of: "rel-aaa", on: fake)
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

    @Test("A pick made while Reset to file metadata is owed goes after it")
    func aPickMadeWhileAResetIsOwedGoesAfterIt() async throws {
        let pick = PendingWrite.pickedPressing.call
        // The pane's *Search* is off while core owes the reset, and the cover
        // picker's *Find release…* returns to the search opened before it.
        try await Self.withPendingWrite(
            .resetToFileMetadata,
            offering: Self.offerUnlinkedCovers,
            first: Self.searchAndGoBack
        ) { run in
            try await Self.pickFromCoverPicker(in: run)
            #expect(run.calls(pick).isEmpty)
            let over = try await run.overBudget(
                .importPane(.pickOverPendingReset),
                settling: "the pick to be sent",
                until: { run.calls(pick).count == 1 }
            ) {
                #expect(
                    run.app.line.handOnHeld(
                        call: PendingWrite.resetToFileMetadata.call
                    )
                )
            }
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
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
        try await ImportPaneFixture.openInMainWindow(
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

    @Test("A sheet's place waits for the title typed before it alone")
    func textTypedAfterASheetPlacementDoesNotHoldItBack() async throws {
        let write = "import.setCandidateEditField"
        let place = PendingWrite.sheetPlace
        try await ImportPaneFixture.openInMainWindow(candidate: place.candidate)
        { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: write)
                try await ImportPaneFixture.typeAlbumTitle(
                    "First Title",
                    in: run
                )
                try await place.press(in: run)
                try await run.settled("the first title to be sent") {
                    run.calls(write).count == 1
                }
                try await ImportPaneFixture.typeAlbumTitle(
                    "Second Title",
                    in: run
                )
                try HostedInput.click(
                    try run.control("Import"),
                    in: run.window
                )
                try await run.settled()
                #expect(run.calls(place.call).isEmpty)
                let over = try await run.overBudget(
                    .importPane(.writeSheetPlaceAfterTitle),
                    settling: "the sheet's place and the next title to be sent",
                    until: { run.calls(write).count == 2 }
                ) {
                    #expect(run.app.line.handOnHeld(call: write))
                }
                #expect(
                    Self.writesSent(in: run) == [write, place.call, write]
                )
                #expect(run.calls("import.startImport").isEmpty)
                #expect(run.app.line.handOnHeld(call: write))
                try await run.settled("the import to be asked for") {
                    run.calls("import.startImport").count == 1
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Where the person picks *Clear metadata*: the pane's *Metadata* menu,
    /// or the menu of the folder's row.
    enum ClearPlace: CaseIterable {
        case pane, listRow

        var call: String {
            switch self {
            case .pane: PendingWrite.clearMetadata.call
            case .listRow: ImportPaneLookupTests.listActionCall
            }
        }

        fileprivate var budget: ImportPaneInteraction {
            switch self {
            case .pane: .writeClearAfterDroppedCover
            case .listRow: .writeListClearAfterDroppedCover
            }
        }

        @MainActor
        fileprivate func clear(in run: HarnessWindow) async throws {
            switch self {
            case .pane:
                try await PendingWrite.clearMetadata.press(in: run)
            case .listRow:
                try await ImportPaneLookupTests.confirm(.clearMetadata, in: run)
                try await run.settled("the question to close") {
                    run.window.attachedSheet == nil
                }
            }
            try await run.settled()
        }
    }

    @Test(
        "Clear metadata is sent once core answered the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearGoesAfterTheDroppedCover(_ place: ClearPlace) async throws {
        let drop = PendingWrite.droppedCover
        try await Self.withDroppedCover { run in
            try await place.clear(in: run)
            #expect(run.calls(place.call).isEmpty)
            let over = try await run.overBudget(
                .importPane(place.budget),
                settling: "Clear metadata to be sent",
                until: { run.calls(place.call).count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Clear metadata does nothing when core refuses the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearBehindARefusedCoverSendsNothing(
        _ place: ClearPlace
    ) async throws {
        let drop = PendingWrite.droppedCover
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withDroppedCover(refusing: true) { run in
            try await place.clear(in: run)
            let over = try await run.overBudget(
                .importPane(.refuseClearOverDroppedCover),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(run.calls(place.call).isEmpty)
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Drops a picture on the cover of the folder, whose row offers *Clear
    /// metadata*, then runs `body` with core's answer to the cover held. When
    /// `refusing`, core refuses the cover.
    private static func withDroppedCover(
        refusing: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        let drop = PendingWrite.droppedCover
        try await ImportPaneFixture.openInMainWindow(candidate: drop.candidate)
        { fake in
            answerPendingWrites(on: fake, refusing: false)
            if refusing { refuseCovers(on: fake) }
            offer(.clearMetadata, in: fake)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await run.withKeyFocus {
                run.app.line.hold(call: drop.call)
                try await drop.press(in: run)
                try await run.settled("the cover to be sent") {
                    run.calls(drop.call).count == 1
                }
                try await body(run)
            }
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
        offering offer: (FakeImport) -> Void = { _ in },
        first prepare: (HarnessWindow) async throws -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(candidate: write.candidate)
        { fake in
            answerPendingWrites(on: fake, refusing: refusing)
            offer(fake)
        } _: { run in
            try await run.withKeyFocus {
                try await prepare(run)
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
    static var candidateWithAnUnboundSheet: FakeImportCandidates.Candidate {
        .init(
            MappingFixtures.reads(
                mapping: MappingFixtures.unboundSheetTable,
                candidateKey: ImportPaneFixture.key,
                folderName: ImportPaneFixture.title
            )
        )
    }
}
