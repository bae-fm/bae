import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacStepActions`, one shot for each row of its preview.
    public static var macStepActionsScenes: [ShotScene] {
        [
            component("mac.component.step-actions.two-buttons", height: 60) {
                MacStepActions {
                    MacButton("Cancel") {}
                    MacButton("Join", kind: .primary) {}
                }
                .frame(maxWidth: .infinity)
            }
        ]
    }
}
