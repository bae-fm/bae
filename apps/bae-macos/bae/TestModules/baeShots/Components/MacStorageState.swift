import BaeKit
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacStorageState`, a release's storage at rest.
    public static let macStorageStateScenes: [ShotScene] = [
        storageState("mac.component.storage-state.local", .onOneDevice),
        storageState(
            "mac.component.storage-state.pinned",
            .inStorage(pinned: true)
        ),
        storageState(
            "mac.component.storage-state.in-cloud",
            .inStorage(pinned: false)
        ),
        storageState(
            "mac.component.storage-state.not-sent-yet",
            .onOtherDevice(device: .active(name: "Ben’s MacBook"))
        ),
    ]
}
