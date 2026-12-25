import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// BaeKit's `Stars` as the iPhone album header draws it, the number and
    /// one star.
    static var iosStarsScenes: [ShotScene] {
        [
            component("ios.component.stars.iphone-number-and-one-star") {
                Stars(rating: .four, size: 16)
                    .background(Theme.surfaceElevated)
            }
        ]
    }
}
