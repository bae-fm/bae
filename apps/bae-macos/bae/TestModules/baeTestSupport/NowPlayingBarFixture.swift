import BaeKit
import BaeKitServices
import BaeKitStore
import Combine
import SwiftUI

@testable import MacServices
@testable import NowPlaying

/// A playing track in the real bar, with local fixture streams and no commands
/// that can start playback or reach a receiver.
@MainActor
enum NowPlayingBarFixture {
    struct Track {
        let playbackStore: PlaybackStore
        var held: [BridgeTrackSpan] = []
        var waitsOnStorage = false
    }

    static func make(
        settings: PlaybackSettings?,
        receiverWithoutVolume: String? = nil,
        castControl: AnyView = AnyView(EmptyView()),
        queueAdds: AnyPublisher<Int, Never> = Empty().eraseToAnyPublisher(),
        track: Track = Track(
            playbackStore: PreviewData.playbackStore(
                positionMs: 102_000,
                durationMs: 303_000
            )
        )
    ) -> MacNowPlayingBar {
        MacNowPlayingBar(
            trackTitle: "Track Title",
            secondaryLine: "Artist Name",
            cover: nil,
            isPlaying: true,
            playbackStore: track.playbackStore,
            buffered: PreviewData.trackBuffered(track.held),
            waitsOnStorage: track.waitsOnStorage,
            showRemainingTime: false,
            settings: settings,
            receiverWithoutVolume: receiverWithoutVolume,
            shuffled: false,
            isQueuePresented: { false },
            onPlayPause: {},
            onNext: {},
            onPrevious: {},
            onSeek: { _ in },
            onToggleRemainingTime: {},
            onVolumeDrag: { _ in },
            onVolumeDragCancelled: {},
            onVolumeChange: { _ in },
            onSetMuted: { _ in },
            onSetShuffle: { _ in },
            onSetQueuePresented: { _ in },
            onSetRepeatMode: { _ in },
            onDropToQueue: { _ in },
            onDropFailed: { _ in },
            onNavigateToAlbum: {},
            queueAddPublisher: queueAdds,
            castControl: castControl
        )
    }
}
