import BaeKit
import BaeKitServices
import SwiftUI
import Testing

@testable import NowPlaying
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Playback controls follow time and level, not text, so they keep their
/// order in Arabic and Hebrew.
@MainActor
struct PlaybackDirectionTests {
    @Test("the transport keeps its order in a right-to-left layout")
    func theTransportKeepsItsOrderFromRightToLeft() async throws {
        let transport = MacTransport(
            isPlaying: true,
            waitsOnStorage: false,
            shuffled: false,
            repeatMode: .off,
            onPlayPause: {},
            onNext: {},
            onPrevious: {},
            onSetShuffle: { _ in },
            onSetRepeatMode: { _ in }
        )
        try await expectOnePicture(
            of: transport,
            size: NSSize(width: 264, height: 60)
        )
    }

    @Test("mute and the volume keep their order in a right-to-left layout")
    func theVolumeKeepsItsOrderFromRightToLeft() async throws {
        let volume = MacVolumeSlider(
            controls: .controls(
                PlaybackSettings(volume: 0.7, isMuted: false, repeatMode: .off)
            ),
            onDrag: { _ in },
            onDragCancelled: {},
            onChange: { _ in },
            onSetMuted: { _ in }
        )
        try await expectOnePicture(
            of: volume,
            size: NSSize(width: 184, height: 60)
        )
    }

    /// `view` draws the same picture in the middle of `size` from right to
    /// left as from left to right.
    private func expectOnePicture(of view: some View, size: NSSize)
        async throws
    {
        let rightToLeft = try await SnapshotTestSupport.picture(
            of: view.environment(\.layoutDirection, .rightToLeft),
            size: size
        )
        let leftToRight = try await SnapshotTestSupport.picture(
            of: view,
            size: size
        )
        #expect(rightToLeft == leftToRight)
    }
}
