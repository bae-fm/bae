import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `StatusChip` in each tone.
    public static let statusChipScenes: [ShotScene] = [
        statusChip("mac.component.status-chip.neutral", .neutral),
        statusChip("mac.component.status-chip.accent", .accent),
        statusChip("mac.component.status-chip.info", .info),
        statusChip("mac.component.status-chip.success", .success),
        statusChip("mac.component.status-chip.warning", .warning),
        statusChip("mac.component.status-chip.danger", .danger),
    ]

    private static func statusChip(_ id: String, _ tone: StatusTone)
        -> ShotScene
    {
        component(id, height: 40) {
            StatusChip(verbatim: "Synced", tone: tone)
        }
    }
}
