import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacListHeading`, one shot for each row of its preview.
    public static var macListHeadingScenes: [ShotScene] {
        [
            component(
                "mac.component.list-heading.default",
                height: 70
            ) {
                MacListHeading(title: "Works")
                    .frame(width: 380, alignment: .leading)
            },
            component(
                "mac.component.list-heading.count",
                height: 70
            ) {
                MacListHeading(title: "Works", count: 2)
                    .frame(width: 480, alignment: .leading)
            },
            component(
                "mac.component.list-heading.see-all",
                height: 70
            ) {
                MacListHeading(title: "Albums", count: 24, onSeeAll: {})
                    .frame(width: 480, alignment: .leading)
            },
            component(
                "mac.component.list-heading.some-not-in-the-library",
                height: 70
            ) {
                MacListHeading(title: "Works", count: 2, held: 1)
                    .frame(width: 480, alignment: .leading)
            },
        ]
    }
}
