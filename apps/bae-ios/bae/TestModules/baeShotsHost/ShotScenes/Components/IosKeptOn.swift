import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosKeptOn` on the local network and away from home, and the one row of
    /// it that the welcome's library details list.
    static var iosKeptOnScenes: [ShotScene] {
        [
            component("ios.component.kept-on.on-the-local-network") {
                IosKeptOn(BoardSync.computer, route: .localNetwork)
            },
            component("ios.component.kept-on.away-from-home") {
                IosKeptOn(BoardSync.computer, route: .internet)
            },
            component("ios.component.kept-on.bare-in-a-list") {
                IosList {
                    IosRow(
                        Text(verbatim: "Status"),
                        value: Text(verbatim: "Synced"),
                        tone: .success
                    )
                    IosRow(storageProvider: BoardSync.keptOn)
                }
            },
        ]
    }
}
