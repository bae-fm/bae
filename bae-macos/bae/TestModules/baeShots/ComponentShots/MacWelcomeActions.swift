import BaeKit
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness
@testable import WelcomeScreen

extension ShotScene {
    /// `MacWelcomeActions`, the first choices on a Mac with no library.
    public static let macWelcomeActionsScenes: [ShotScene] = [
        component(
            "mac.component.welcome-actions.resting",
            width: 244,
            height: 130
        ) {
            MacWelcomeActions(
                disabled: false,
                onCreate: {},
                onScanCode: {},
                onEnterCode: {}
            )
        }
    ]
}
