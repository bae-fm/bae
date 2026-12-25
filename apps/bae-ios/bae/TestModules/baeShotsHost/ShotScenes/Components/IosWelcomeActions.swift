import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosWelcomeActions` at rest, with the preview's edge space above and
    /// below.
    static var iosWelcomeActionsScenes: [ShotScene] {
        [
            component("ios.component.welcome-actions.resting") {
                IosWelcomeActions(onScanCode: {}, onEnterCode: {})
                    .padding(.vertical, ThemeSpace.edge)
            }
        ]
    }
}
