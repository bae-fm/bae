import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosActivityButton` in each of its looks.
    static let iosActivityButtonScenes: [ShotScene] = [
        component("ios.component.activity-button.moving") {
            IosActivityButton(.moving) {}
        },
        component("ios.component.activity-button.attention") {
            IosActivityButton(.attention) {}
        },
        component("ios.component.activity-button.paused") {
            IosActivityButton(.paused) {}
        },
    ]
}
