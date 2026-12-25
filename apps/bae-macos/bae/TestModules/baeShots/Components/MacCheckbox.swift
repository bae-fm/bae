import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacCheckbox`, off and on.
    public static var macCheckboxScenes: [ShotScene] {
        [
            component("mac.component.checkbox.off", height: 40) {
                MacCheckbox("Group by artist", isOn: .constant(false))
                    .themeText(.body)
            },
            component("mac.component.checkbox.on", height: 40) {
                MacCheckbox("Group by artist", isOn: .constant(true))
                    .themeText(.body)
            },
        ]
    }
}
