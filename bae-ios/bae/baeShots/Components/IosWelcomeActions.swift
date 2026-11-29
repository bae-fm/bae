import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosWelcomeActions` at rest, with the preview's edge space above and
    /// below.
    static let iosWelcomeActionsScenes: [ShotScene] = [
        component("ios.component.welcome-actions.resting") {
            IosWelcomeActions(onScanCode: {}, onEnterCode: {})
                .padding(.vertical, ThemeSpace.edge)
        }
    ]
}
