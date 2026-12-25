import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import NowPlaying
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The seek bar stays in the now-playing bar while a track loads, drawing
/// the parts of the track whose bytes are here, and an arc turns around Play
/// while the load waits on storage, standing still in a shot.
@MainActor
@Suite("Now-playing storage wait")
struct NowPlayingStorageWaitTests {
    @Test("a load waiting on storage turns the arc and keeps the seek bar")
    func waitTurnsTheArc() async throws {
        let held = [BridgeTrackSpan(start: 0, end: 0.08)]
        let size = NSSize(width: 1_100, height: 120)
        try await AppHostedWindow.with(
            bar(held: held)
                .frame(width: size.width, height: size.height),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let descendants = SnapshotTestSupport.descendants(of: host)
            let arc = try #require(
                descendants.compactMap { $0 as? StorageWaitArcNSView }.first
            )
            #expect(!arc.isHidden)
            #expect(arc.isTurning)
            #expect(arc.accessibilityLabel() == "Downloading the track…")
            let slider = try #require(
                descendants.compactMap { $0 as? SeekSlider }.first
            )
            #expect(slider.bar.spans == held)
        }
    }

    @Test("a shot's fixed clock holds the arc still")
    func fixedClockHoldsTheArc() async throws {
        let size = NSSize(width: 1_100, height: 120)
        try await AppHostedWindow.with(
            bar(held: [])
                .environment(\.clockNow, ShotClock.now)
                .frame(width: size.width, height: size.height),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let arc = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? StorageWaitArcNSView }.first
            )
            #expect(!arc.isHidden)
            #expect(!arc.isTurning)
        }
    }

    @Test("a track that waits on no storage shows no arc")
    func aTrackThatDoesNotWaitShowsNoArc() async throws {
        let size = NSSize(width: 1_100, height: 120)
        try await AppHostedWindow.with(
            bar(held: [], waits: false)
                .frame(width: size.width, height: size.height),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let arc = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? StorageWaitArcNSView }.first
            )
            #expect(arc.isHidden)
            #expect(!arc.isTurning)
        }
    }

    private func bar(held: [BridgeTrackSpan], waits: Bool = true) -> some View {
        NowPlayingBarFixture.make(
            settings: PlaybackSettings(
                volume: 0.7,
                isMuted: false,
                repeatMode: .off
            ),
            track: NowPlayingBarFixture.Track(
                playbackStore: PreviewData.playbackStore(
                    positionMs: 0,
                    durationMs: 200_000
                ),
                held: held,
                waitsOnStorage: waits
            )
        )
    }
}
