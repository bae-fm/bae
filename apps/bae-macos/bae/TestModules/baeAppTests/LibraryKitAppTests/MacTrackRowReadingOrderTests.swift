import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import AlbumTracks
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A track row's pieces read in the order the board draws them: the number
/// where the row has one, the title, the line under it, the length. Read
/// through the accessibility API, as a screen reader reads: SwiftUI builds its
/// elements only for such a client.
@MainActor
@Suite("Track row reading order")
struct MacTrackRowReadingOrderTests {
    @Test("a row with artists reads number, title, artists, length")
    func compilationRow() async throws {
        let texts = try await words(
            of: MacTrackRow(
                track: PreviewData.previewTrack(
                    title: "Low Tide Hours",
                    position: "4",
                    durationMs: 303_000,
                    displayArtist: "Mara Quill"
                ),
                artist: "Mara Quill",
                positionWidth: MacTrackRow.leadingSlotMinWidth,
                rating: .hidden,
                onPlay: {},
                onTogglePlayPause: {}
            ),
            size: NSSize(width: 840, height: 52)
        )
        #expect(
            texts == ["4", "Low Tide Hours", "Mara Quill", "5:03"],
            "read \(texts)"
        )
    }

    @Test("a listed row with no credits reads its album under its title")
    func listedRowWithNoCredits() async throws {
        var track = PreviewData.queueEntries[0].track
        track.display.artistLine = nil
        let texts = try await words(
            of: MacTrackRow(listed: track, current: nil),
            size: NSSize(width: 840, height: 70)
        )
        #expect(
            texts == ["Track Title 1", "Album Title A", "3:30"],
            "read \(texts)"
        )
    }

    private func words(
        of row: MacTrackRow,
        size: NSSize
    ) async throws -> [String] {
        try await SnapshotTestSupport.withHostedWindow(
            row.frame(width: size.width, height: size.height)
                // A listed row draws its track's cover.
                .environment(PreviewData.artImageStore()),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "a track row"
            )
            return tree.nodes.compactMap(\.textWords)
        }
    }
}
