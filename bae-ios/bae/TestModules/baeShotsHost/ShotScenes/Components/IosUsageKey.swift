import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosUsageKey` of each kind, 2.4 GB.
    static let iosUsageKeyScenes: [ShotScene] = [
        usageKey("ios.component.usage-key.pinned", .pinned),
        usageKey("ios.component.usage-key.cache", .cache),
        usageKey("ios.component.usage-key.library", .library),
        usageKey("ios.component.usage-key.from-before-the-reset", .beforeReset),
    ]

    private static func usageKey(_ id: String, _ kind: BridgeStorageKind) -> ShotScene {
        component(id) {
            IosUsageKey(
                color: kind.color,
                title: kind.title,
                size: UInt64(2_400_000_000).fileSizeText
            )
        }
    }
}
