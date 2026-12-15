import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacBackButton`, back to the page before.
    public static let macBackButtonScenes: [ShotScene] = [
        component("mac.component.back-button.default", page: true, height: 60) {
            MacBackButton(backTitle: "Playlists", onBack: {})
        }
    ]
}
