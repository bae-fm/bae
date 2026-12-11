import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosListHeading`: plain, set in after a lead column, and quiet.
    static let iosListHeadingScenes: [ShotScene] = [
        component("ios.component.list-heading.default") {
            IosListHeading(Text("Albums"))
        },
        component("ios.component.list-heading.lead") {
            IosListHeading(Text("Albums"), lead: true)
        },
        component("ios.component.list-heading.quiet") {
            IosListHeading(Text("Albums"), quiet: true)
        },
    ]
}
