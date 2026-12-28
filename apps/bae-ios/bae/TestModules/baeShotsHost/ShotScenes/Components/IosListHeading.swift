import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosListHeading`: plain, set in after a lead column, quiet, with a count,
    /// with a count of which the library holds some, and with a count and See
    /// all.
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
        component("ios.component.list-heading.count") {
            IosListHeading(Text("Works"), count: 2)
        },
        component("ios.component.list-heading.some-not-in-the-library") {
            IosListHeading(Text("Works"), count: 2, inLibrary: 1)
        },
        component("ios.component.list-heading.see-all") {
            IosListHeading(Text("Albums"), count: 24, seeAll: {})
        },
    ]
}
