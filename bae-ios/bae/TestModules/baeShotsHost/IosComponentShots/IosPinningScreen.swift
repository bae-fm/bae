import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPinningScreen` 420 points tall over a slot: pinning, after a
    /// failed pin, paused, and with nothing to pin.
    static let iosPinningScreenScenes: [ShotScene] = [
        component("ios.component.pinning-screen.pinning") {
            pinningScreen(IosPinningState(failed: false, paused: false, idle: false))
        },
        component("ios.component.pinning-screen.failed") {
            pinningScreen(IosPinningState(failed: true, paused: false, idle: false))
        },
        component("ios.component.pinning-screen.paused") {
            pinningScreen(IosPinningState(failed: false, paused: true, idle: false))
        },
        component("ios.component.pinning-screen.nothing-to-pin") {
            pinningScreen(IosPinningState(failed: false, paused: false, idle: true))
        },
    ]

    private static func pinningScreen(_ state: IosPinningState) -> some View {
        IosPinningScreen(
            back: Text("Albums"),
            state: state,
            onRetry: {},
            onPause: {}
        ) {
            PreviewSlot("Content")
        }
        .frame(height: 420)
    }
}
