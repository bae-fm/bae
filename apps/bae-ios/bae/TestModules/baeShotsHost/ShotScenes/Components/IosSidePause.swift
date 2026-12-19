import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSidePause`, the alert for the end of a side or disc: waiting for
    /// Play, counting down to the next side, for a disc, and with its switch
    /// off.
    static let iosSidePauseScenes: [ShotScene] = [
        sidePause("ios.component.side-pause.default", ended: .sided(sideLetter: "A")),
        sidePause(
            "ios.component.side-pause.countdown",
            ended: .sided(sideLetter: "A"),
            seconds: 12
        ),
        sidePause("ios.component.side-pause.disc", ended: .disc(disc: 1)),
        sidePause(
            "ios.component.side-pause.unchecked",
            ended: .sided(sideLetter: "A"),
            keepsPausing: false
        ),
    ]

    private static func sidePause(
        _ id: String,
        ended: BridgeSideHeading,
        seconds: TimeInterval? = nil,
        keepsPausing: Bool = true
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let prompt = BridgeSidePausePrompt(
                id: "side-pause",
                ended: ended,
                countdown: seconds.map {
                    BridgeCountdown(
                        key: "core.playback.pause.side_ended.countdown",
                        until: BaeShotLook.clock.addingTimeInterval($0 - 0.05)
                    )
                }
            )
            return ShotStage(
                IosSidePause(
                    title: prompt.title(),
                    countdown: prompt.countdown,
                    switchLabel: prompt.keepPausingLabel(),
                    keepPausing: .constant(keepsPausing),
                    onAnswer: { _ in }
                )
            )
        }
    }
}
