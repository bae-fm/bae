import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// BaeKit's `StatusChip` as the iPhone draws it, in the chip role's iOS
    /// style.
    static var statusChipScenes: [ShotScene] {
        [
            component("ios.component.status-chip.ios") {
                StatusChip(Text(verbatim: "Synced"))
                    .background(Theme.surfaceElevated)
            }
        ]
    }
}
