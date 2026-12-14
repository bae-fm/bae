import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSwitch`, on and off.
    public static let macSwitchScenes: [ShotScene] = [
        component("mac.component.switch.on", height: 50) {
            MacSwitch("Restore on launch", isOn: .constant(true))
        },
        component("mac.component.switch.off", height: 50) {
            MacSwitch("Restore on launch", isOn: .constant(false))
        },
        component("mac.component.switch.disabled", height: 50) {
            MacSwitch("Restore on launch", isOn: .constant(true))
                .disabled(true)
        },
    ]
}
