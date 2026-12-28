import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What a row draws for the import that owns its candidate, and while
/// MusicBrainz keeps the candidate waiting. Where the candidate stands is
/// core's answer and core tests it; these are about what each answer draws.
@Suite("Rows of an import in flight", .serialized)
@MainActor
struct ImportStandingRowTests {
    private static let rowSize = NSSize(width: 340, height: 80)

    @Test("a queued import's Done row draws no bar")
    func queuedDoneRow() async throws {
        let row = PreviewData.triageRowDoneFromTags
        let idle = try await drawn(row: row)
        let queued = try await drawn(row: row, status: .queuedToImport)
        let runningStep = BridgeImportStep.running(phase: .readingFiles)
        let running = try await drawn(
            row: row,
            status: .line(line: .importing(step: runningStep))
        )

        #expect(queued.bars == 0)
        #expect(queued.height == idle.height)
        #expect(running.bars == 1)
    }

    @Test(
        "a row kept waiting says MusicBrainz is busy",
        arguments: [
            BridgeTriageStateLine.importing(
                step: .preparing(step: .musicBrainzBusy)
            ),
            .musicBrainzBusy,
        ]
    )
    func busyMusicBrainzRow(line: BridgeTriageStateLine) async throws {
        var row = PreviewData.triageRowDoneFromTags
        row.live.status = .line(line: line)

        try await AppHostedWindow.with(
            MacImportRow(row: row, coverContent: nil, isGroupMember: false),
            in: .mainWindow,
            size: Self.rowSize
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let words =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the row"
                )
                .nodes.compactMap(\.textWords)
            #expect(
                words.contains("MusicBrainz is busy. Waiting…"),
                "the row shows \(words)"
            )
        }
    }

    private struct Drawn {
        let bars: Int
        let height: CGFloat
    }

    private func drawn(
        row: BridgeTriageRow,
        status: BridgeTriageRowStatus? = nil
    ) async throws -> Drawn {
        var row = row
        row.live.status = status
        return try await drawn(
            MacImportRow(
                row: row,
                coverContent: nil,
                isGroupMember: false
            )
        )
    }

    private func drawn(_ row: some View, height: CGFloat = rowSize.height)
        async throws -> Drawn
    {
        let size = NSSize(width: Self.rowSize.width, height: height)
        return try await AppHostedWindow.with(
            row
                .preferredColorScheme(.light)
                .background(.white)
                .frame(width: size.width),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            return Drawn(
                bars: SnapshotTestSupport.descendants(of: host)
                    .filter { $0 is ProgressTrackNSView }
                    .count,
                height: host.fittingSize.height
            )
        }
    }
}
