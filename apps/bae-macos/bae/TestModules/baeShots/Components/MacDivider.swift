import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacDivider`, one shot for each row of its preview.
    public static var macDividerScenes: [ShotScene] {
        [
            component("mac.component.divider.default", page: true, height: 60) {
                MacDivider()
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        ]
    }
}
