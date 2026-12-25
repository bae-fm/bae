import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosAccentPicker` in an `IosList` across 340 points, pink chosen.
    static var iosAccentPickerScenes: [ShotScene] {
        [
            component("ios.component.accent-picker.resting") {
                IosList {
                    IosAccentPicker(selected: .pink) { _ in }
                }
                .frame(width: 340)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        ]
    }
}
