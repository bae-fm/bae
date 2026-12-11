import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosMatchCode` on a screen, with the words it waits on, and inside
    /// an alert's words.
    static let iosMatchCodeScenes: [ShotScene] = [
        component("ios.component.match-code.on-a-screen") {
            IosMatchCode("412 778", waiting: Text("Waiting for your other device…"))
        },
        component("ios.component.match-code.in-an-alert") {
            IosMatchCode("412 778", dialog: true)
        },
    ]
}
