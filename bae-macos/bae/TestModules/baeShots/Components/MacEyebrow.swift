import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacEyebrow`, one shot for each row of its preview.
    public static let macEyebrowScenes: [ShotScene] = [
        component("mac.component.eyebrow.default", page: true, height: 50) {
            MacEyebrow(verbatim: "Side A")
        }
    ]
}
