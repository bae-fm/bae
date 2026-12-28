import BaeKitStore
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosProgressRing`, filled as far as a share and turning its arc.
    static let iosProgressRingScenes: [ShotScene] = [
        component("ios.component.progress-ring.progress") {
            IosProgressRing(.fixed(0.4))
        },
        component("ios.component.progress-ring.turning") {
            IosProgressRing(.turning)
        },
    ]
}
