import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacStepper`, named by what it counts.
    public static let macStepperScenes: [ShotScene] = [
        component("mac.component.stepper.default", height: 40) {
            MacStepper(label: "Number of CD", value: 1, step: { _ in })
        },
        component("mac.component.stepper.off", height: 40) {
            MacStepper(
                label: "Number of CD",
                value: 1,
                step: { _ in },
                off: true
            )
        },
    ]
}
