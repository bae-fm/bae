import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSection`, one shot for each row of its preview.
    public static let macSectionScenes: [ShotScene] = [
        component("mac.component.section.default", page: true, height: 110) {
            ShotForm(afterSection: true) {
                MacSection("People") {
                    Text("The section’s content")
                }
            }
        }
    ]
}
