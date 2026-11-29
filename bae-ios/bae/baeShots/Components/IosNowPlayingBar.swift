import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosNowPlayingBar`: playing 1:42 into 5:03, paused, waiting on
    /// storage, with no cover, when what plays can't be read, and playing
    /// on a receiver.
    static let iosNowPlayingBarScenes: [ShotScene] = [
        pictured("ios.component.now-playing-bar.playing") {
            nowPlayingBar(.boardTrack())
        },
        pictured("ios.component.now-playing-bar.paused") {
            nowPlayingBar(.boardTrack(), playing: false)
        },
        pictured("ios.component.now-playing-bar.waiting") {
            nowPlayingBar(.boardTrack(), waiting: true)
        },
        pictured("ios.component.now-playing-bar.no-cover") {
            nowPlayingBar(.boardTrack(cover: false))
        },
        pictured("ios.component.now-playing-bar.error") {
            nowPlayingBar(.failed("Could not read what is playing."))
        },
        pictured("ios.component.now-playing-bar.casting") {
            nowPlayingBar(.boardTrack(casting: "Living Room"))
        },
    ]

    /// The bar over the foot of a screen, its line `playedShare` along.
    static func nowPlayingBar(
        _ track: IosNowPlayingBarTrack,
        playing: Bool = true,
        waiting: Bool = false,
        playedShare: Double = 102.0 / 303
    ) -> IosNowPlayingBar {
        IosNowPlayingBar(
            track: track,
            playing: playing,
            waiting: waiting,
            position: LatestStream<BridgeTrackPosition>
                .trackPositions(
                    holding: [
                        "board": BridgeTrackPosition(
                            positionMs: 102_000,
                            durationMs: 303_000,
                            progress: playedShare,
                            seeks: 0
                        )
                    ]
                )
                .source(for: "board"),
            onPlayPause: {},
            onNext: {},
            onOpen: {}
        )
    }
}

extension IosNowPlayingBarTrack {
    /// The boards' track, Low Tide Hours by Mara Quill, with its cover or
    /// without, playing here or on the receiver `casting`.
    static func boardTrack(cover: Bool = true, casting: String? = nil) -> Self {
        .track(
            title: "Low Tide Hours",
            artist: "Mara Quill",
            cover: cover ? ShotScene.picture("Low Tide Hours") : nil,
            casting: casting
        )
    }
}
