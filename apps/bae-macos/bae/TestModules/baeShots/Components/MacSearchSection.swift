import AppKit
import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSearchSection`, one shot for each row of its preview.
    public static var macSearchSectionScenes: [ShotScene] {
        [
            component(
                "mac.component.search-section.default",
                page: true,
                height: 60
            ) {
                MacSearchSection("Albums")
                    .frame(width: 380, alignment: .leading)
            }
        ]
    }
}
