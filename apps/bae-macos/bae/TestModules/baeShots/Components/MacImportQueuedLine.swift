import AppKit
import BaeKit
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportQueuedLine`, as its preview draws it.
    public static let macImportQueuedLineScenes: [ShotScene] = [
        component("mac.component.import-queued-line.queued", height: 30) {
            MacImportQueuedLine()
        }
    ]
}
