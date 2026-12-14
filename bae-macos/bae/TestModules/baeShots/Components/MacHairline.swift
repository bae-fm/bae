import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacHairline`, one shot for each row of its preview.
    public static let macHairlineScenes: [ShotScene] = [
        component("mac.component.hairline.default", page: true, height: 60) {
            MacHairline()
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    ]
}
