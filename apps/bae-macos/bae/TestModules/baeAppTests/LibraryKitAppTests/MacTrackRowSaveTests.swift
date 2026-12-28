import AppKit
import BaeKit
import BaeKitStore
import SwiftUI
import Testing

@testable import AlbumTracks
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A row of a track whose Save as runs shows a ring in place of the track's
/// length.
@MainActor
@Suite("Track row during a save")
struct MacTrackRowSaveTests {
    @Test("a row that appears during a save shows its share")
    func aRowThatAppearsDuringASaveShowsItsShare() async throws {
        let track = PreviewData.queueEntries[0].track
        let saves = LatestStream<Double>
            .trackSaveShares(holding: [track.trackId: 0.25])
        let size = NSSize(width: 840, height: 52)

        try await SnapshotTestSupport.withHostedWindow(
            MacTrackRow(listed: track, current: nil)
                .frame(width: size.width, height: size.height)
                .environment(PreviewData.artImageStore())
                .environment(\.trackSaves, saves),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            let ring = try #require(
                host.firstDescendant(ofType: ProgressRingNSView.self),
                "the row draws no ring"
            )
            let filled = ring.layer?.sublayers?
                .compactMap { $0 as? CAShapeLayer }
                .last?
                .strokeEnd
            #expect(filled == 0.25)
            let words =
                try AccessibilityTree.read(
                    of: window,
                    subject: "a track row"
                )
                .nodes.compactMap(\.textWords)
            #expect(!words.contains("3:30"), "read \(words)")
        }
    }

    @Test("a row on screen shows the ring while its track is saved")
    func aRowOnScreenShowsTheRingWhileItsTrackIsSaved() async throws {
        let track = PreviewData.queueEntries[0].track
        let saves = LatestStream<Double>.written()
        let size = NSSize(width: 840, height: 52)

        try await SnapshotTestSupport.withHostedWindow(
            MacTrackRow(listed: track, current: nil)
                .frame(width: size.width, height: size.height)
                .environment(PreviewData.artImageStore())
                .environment(\.trackSaves, saves.stream),
            size: size
        ) { window, host in
            @MainActor
            func ring() -> ProgressRingNSView? {
                host.firstDescendant(ofType: ProgressRingNSView.self)
            }
            @MainActor
            func words() throws -> [String] {
                try AccessibilityTree.read(of: window, subject: "a track row")
                    .nodes.compactMap(\.textWords)
            }
            try await SnapshotTestSupport.settle(host)
            #expect(ring() == nil)
            try #expect(words().contains("3:30"))

            saves.set(0.5, for: track.trackId)
            try await Wait.untilLaidOut(host) { ring() != nil }
            try await SnapshotTestSupport.settle(host)
            let filled = ring()?.layer?.sublayers?
                .compactMap { $0 as? CAShapeLayer }
                .last?
                .strokeEnd
            #expect(filled == 0.5)
            try #expect(!words().contains("3:30"))

            saves.remove(track.trackId)
            try await Wait.untilLaidOut(host) { ring() == nil }
            try await SnapshotTestSupport.settle(host)
            try #expect(words().contains("3:30"))
        }
    }
}
