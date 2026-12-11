import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacBox`, one shot for each row of its preview.
    public static let macBoxScenes: [ShotScene] = [
        component("mac.component.box.empty", width: 580, height: 108) {
            MacBox(empty: "No shared folders yet") {}
        },
        component("mac.component.box.rows", width: 580, height: 160) {
            ShotBox {
                MacRow("This Mac") {}
                MacRow("Phone") {}
                MacRow("Laptop") {}
            }
        },
    ]
}
