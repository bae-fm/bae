import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import ShotsHarness

extension ShotScene {
    /// `MacSidePause`, the card that hangs from the top of the window: the
    /// side's end with the countdown running, the side's end without one, and
    /// the end of a disc.
    public static let macSidePauseScenes: [ShotScene] = [
        sidePause(
            "mac.component.side-pause.counting-down",
            ended: .sided(sideLetter: "A"),
            countdownKey: "core.playback.pause.side_ended.countdown"
        ),
        sidePause(
            "mac.component.side-pause.paused",
            ended: .sided(sideLetter: "A"),
            countdownKey: nil
        ),
        sidePause(
            "mac.component.side-pause.disc",
            ended: .disc(disc: 2),
            countdownKey: "core.playback.pause.disc_ended.countdown"
        ),
        sidePause(
            "mac.component.side-pause.box-cleared",
            ended: .sided(sideLetter: "A"),
            countdownKey: nil,
            keepPausing: false
        ),
    ]

    /// The track the card's pause stopped on.
    private static let pausedTrack = BridgeNowPlayingTrack(
        track: BridgePlayingTrack(trackId: "t-harbor-lights", durationMs: nil),
        display: .library(
            track: BridgeListedTrack(
                trackId: "t-harbor-lights",
                display: BridgeTrackDisplay(
                    title: "Harbor Lights",
                    artistLine: .named("Mara Quill"),
                    albumId: "a-01",
                    releaseId: "r-01",
                    albumTitle: "Low Tide Hours",
                    coverImage: nil
                ),
                durationClock: .length(ms: 0),
                durationMs: 0,
                rating: .hidden
            )
        )
    )

    private static func sidePause(
        _ id: String,
        ended: BridgeSideHeading,
        countdownKey: String?,
        keepPausing: Bool = true
    ) -> ShotScene {
        ShotScene(
            id: id,
            size: CGSize(width: 874, height: 340),
            frame: .component
        ) {
            let store = PlaybackStore()
            let prompt = BridgeSidePausePrompt(
                id: "side-pause",
                ended: ended,
                countdown: countdownKey.map {
                    BridgeCountdown(
                        key: $0,
                        until: ShotClock.moment(secondsLeft: 11.95)
                    )
                }
            )
            store.apply(
                .paused(
                    track: Self.pausedTrack,
                    reason: .sideEnded(prompt: prompt)
                )
            )
            // The card starts with its box checked, and a shot cannot click
            // it, so the cleared card is drawn from its face with the box
            // cleared, as the card holds it after a click.
            if !keepPausing {
                return ShotStage(
                    Color.clear
                        .background(Theme.surface)
                        .overlay(alignment: .top) {
                            MacSidePause(
                                prompt: prompt,
                                keepPausing: .constant(false),
                                onAnswer: { _ in }
                            )
                        }
                )
            }
            return ShotStage(
                Color.clear
                    .background(Theme.surface)
                    .sidePausePromptAlert(showError: { _ in })
                    .environment(store)
                    .environment(Playback.stub())
            )
        }
    }
}
