import BaeKit
import BaeKitViews
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// BaeKit's `StatusChip` as the iPhone draws it, in the chip role's iOS
    /// style.
    static let statusChipScenes: [ShotScene] = [
        component("ios.component.status-chip.ios") {
            StatusChip(Text(verbatim: "Synced"))
        }
    ]
}
