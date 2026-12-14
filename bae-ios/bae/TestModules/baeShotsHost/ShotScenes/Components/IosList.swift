import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosList` of three rows that each open a screen.
    static let iosListScenes: [ShotScene] = [
        component("ios.component.list.rows") {
            IosList {
                IosRow(Text("Appearance"), press: .opens {})
                IosRow(Text("Playback"), press: .opens {})
                IosRow(Text("Storage"), press: .opens {})
            }
        }
    ]
}
