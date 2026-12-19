import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `Logo`, the sheep over the word, at rest. The row of the sheep floating
    /// over its glow is 842 points wide, wider than the screen a shot draws,
    /// so it and the preview's other rows draw for the design only.
    static let logoScenes: [ShotScene] = [
        component("ios.component.logo.pair") {
            Logo(size: 120, bob: false, glow: false)
        },
        component("ios.component.logo.no-kind") {
            Logo(size: 120, bob: false, glow: false)
        },
    ]
}
