import BaeKit
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// `MacActivityButton` as the title bar shows it while bytes move, while
    /// a problem is listed and while a queue is held.
    public static let macActivityButtonScenes: [ShotScene] = [
        activityButton(
            "mac.component.activity-button.moving",
            movingActivity
        ),
        activityButton(
            "mac.component.activity-button.attention",
            attentionActivity
        ),
        activityButton(
            "mac.component.activity-button.paused",
            pausedActivity
        ),
    ]

    private static func activityButton(
        _ id: String,
        _ activity: ActivityShot
    ) -> ShotScene {
        component(id, width: 64, height: 60) {
            MacActivityButton()
                .environment(
                    activityStore(activity, bars: [.uploads: 0.49])
                )
                .environment(SubsonicStore())
                .environment(SettingsNavigation())
        }
    }
}
