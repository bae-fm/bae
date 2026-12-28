import AppKit
import BaeKit
import FakeCore
import Foundation

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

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
        var candidate = ImportPaneFixture.candidateWithAnUnboundSheet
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
            try await ImportPaneFixture.openAudioMenu(in: run)
            try OpenMenu.press(MappingFixtures.containerId)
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
            try await ImportPaneFixture.listReleases(in: run)
            try ImportPaneFixture.pick("6006-2", in: run)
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
                    hasGroups: false,
                    musicbrainzBusy: false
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
