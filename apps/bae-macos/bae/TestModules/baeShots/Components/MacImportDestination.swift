import BaeKit
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacImportDestination`, the pop-up of where an import goes.
    public static var macImportDestinationScenes: [ShotScene] {
        [
            component("mac.component.import-destination.this-mac", height: 60) {
                MacImportDestination(destination: .thisDevice, select: { _ in })
            },
            component("mac.component.import-destination.cloud", height: 60) {
                MacImportDestination(destination: .cloud, select: { _ in })
            },
            component("mac.component.import-destination.off", height: 60) {
                MacImportDestination(destination: .cloud, select: { _ in })
                    .disabled(true)
            },
        ]
    }
}
