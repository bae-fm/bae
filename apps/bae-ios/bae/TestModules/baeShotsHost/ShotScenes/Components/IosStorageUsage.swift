import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosStorageUsage` in an `IosList` across 370 points: the board's
    /// usual breakdown, and the same with data a reset left.
    static var iosStorageUsageScenes: [ShotScene] {
        [
            component("ios.component.storage-usage.usual") {
                storageUsage(BoardStorage.usual)
            },
            component("ios.component.storage-usage.from-before-a-reset") {
                storageUsage(BoardStorage.beforeReset)
            },
        ]
    }

    private static func storageUsage(_ storage: BridgeDeviceStorage) -> some View {
        IosList {
            IosStorageUsage(usage: StorageUsage(storage))
        }
        .frame(width: 370)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
