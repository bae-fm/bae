import BaeKitViews
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSwitch`: on, off, and dimmed while it can't change.
    static let iosSwitchScenes: [ShotScene] = [
        component("ios.component.switch.on") {
            IosSwitch(Text("Restore on launch"), isOn: true, set: LatestAction { _ in })
        },
        component("ios.component.switch.off") {
            IosSwitch(Text("Restore on launch"), isOn: false, set: LatestAction { _ in })
        },
        component("ios.component.switch.disabled") {
            IosSwitch(Text("Restore on launch"), isOn: true, set: LatestAction { _ in }, off: true)
        },
    ]
}
