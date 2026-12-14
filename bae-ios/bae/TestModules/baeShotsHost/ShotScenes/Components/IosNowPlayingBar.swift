import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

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

    /// The bar over the foot of a screen, its track standing 1:42 into 5:03.
    static func nowPlayingBar(
        _ track: IosNowPlayingBarTrack,
        playing: Bool = true,
        waiting: Bool = false
    ) -> IosNowPlayingBar {
        let playbackStore = PlaybackStore()
        playbackStore.applyTimeline(
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: "board",
                    positionMs: 102_000,
                    durationMs: 303_000,
                    moving: false,
                    atMs: 0,
                    seeks: 0
                ),
                preview: nil
            )
        )
        return IosNowPlayingBar(
            track: track,
            playing: playing,
            waiting: waiting,
            playbackStore: playbackStore,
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
