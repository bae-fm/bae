import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSwitch`, on and off.
    public static var macSwitchScenes: [ShotScene] {
        [
            component("mac.component.switch.on", height: 50) {
                MacSwitch(
                    "Restore on launch",
                    isOn: true,
                    action: SwitchAction(),
                    set: { _ in }
                )
            },
            component("mac.component.switch.off", height: 50) {
                MacSwitch(
                    "Restore on launch",
                    isOn: false,
                    action: SwitchAction(),
                    set: { _ in }
                )
            },
            component("mac.component.switch.disabled", height: 50) {
                MacSwitch(
                    "Restore on launch",
                    isOn: true,
                    action: SwitchAction(),
                    set: { _ in }
                )
                .disabled(true)
            },
        ]
    }
}
