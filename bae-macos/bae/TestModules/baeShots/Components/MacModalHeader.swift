import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacModalHeader`, a sheet's title with its second line and button.
    public static let macModalHeaderScenes: [ShotScene] = [
        component("mac.component.modal-header.default", width: 544, height: 80)
        {
            MacModalHeader(
                title: "Edit release",
                subtitle: "Low Tide Hours · CD"
            ) {
                MacButton("Close") {}
            }
        },
        component("mac.component.modal-header.large", width: 544, height: 90) {
            MacModalHeader(
                title: "Edit release",
                subtitle: "Low Tide Hours · CD",
                large: true
            ) {
                MacButton("Close") {}
            }
        },
    ]
}
