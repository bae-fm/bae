import BaeKit
import FakeCore

@testable import baeImportTestSupport
@testable import baeTestSupport

/// How the fake core answers the pane's writes in the tests of an *Import*
/// pressed before core answered one.
extension ImportPaneWriteTests {
    /// Core refuses the pick of the release `refused`, takes each other
    /// pick, and starts the import.
    static func refusePick(of refused: String, on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .selectRelease(let link)
                where link.record.key == refused:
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
    }

    /// Core refuses each cover and takes each other write.
    static func refuseCovers(on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                if case .setCover = command {
                    throw ImportPaneFixture.titleRefusal
                }
                return candidate
            }
        }
    }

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
}
