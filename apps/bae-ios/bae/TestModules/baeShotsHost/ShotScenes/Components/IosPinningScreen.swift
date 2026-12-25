import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinningScreen` 420 points tall over a slot: pinning, after a
    /// failed pin, paused, and with nothing to pin.
    static var iosPinningScreenScenes: [ShotScene] {
        [
            ShotScene(id: "ios.component.pinning-screen.pinning", frame: .component) {
                ShotStage(
                    asScreen: pinningScreen(
                        IosPinningState(failed: false, paused: false, idle: false)
                    )
                )
            },
            ShotScene(id: "ios.component.pinning-screen.failed", frame: .component) {
                ShotStage(
                    asScreen: pinningScreen(
                        IosPinningState(failed: true, paused: false, idle: false)
                    )
                )
            },
            ShotScene(id: "ios.component.pinning-screen.paused", frame: .component) {
                ShotStage(
                    asScreen: pinningScreen(
                        IosPinningState(failed: false, paused: true, idle: false)
                    )
                )
            },
            ShotScene(id: "ios.component.pinning-screen.nothing-to-pin", frame: .component) {
                ShotStage(
                    asScreen: pinningScreen(
                        IosPinningState(failed: false, paused: false, idle: true)
                    )
                )
            },
        ]
    }

    private static func pinningScreen(_ state: IosPinningState) -> some View {
        IosPinningScreen(
            back: Text("Albums"),
            state: state,
            onRetry: {},
            onPause: {}
        ) {
            PreviewSlot("Content")
        }
    }
}
