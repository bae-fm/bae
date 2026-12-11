import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacCloseButton`, one shot for each row of its preview.
    public static let macCloseButtonScenes: [ShotScene] = [
        component("mac.component.close-button.close", height: 60) {
            MacCloseButton(onClose: {})
        }
    ]
}
