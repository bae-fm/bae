import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// How the fake core answers the pane's writes, and an *Import* pressed before
/// core answered one.
extension ImportPaneFixture {
    /// Core's answers to the pane's searches and writes and to the import. A
    /// write leaves the candidate as it was. When `refusing`, it throws, or
    /// stores on the candidate why core refused it.
    static func answerPendingWrites(
        on fake: FakeImport,
        refusing: Bool,
        refusingLater later: LaterChange? = nil
    ) {
        ImportPaneFixture.answerSearch(fake)
        ImportPaneFixture.answerSheetLines(on: fake)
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
}
