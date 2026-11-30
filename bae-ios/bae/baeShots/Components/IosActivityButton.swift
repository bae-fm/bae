import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosActivityButton` in each of its looks.
    static let iosActivityButtonScenes: [ShotScene] = [
        component("ios.component.activity-button.moving") {
            IosActivityButton(IosActivityState(queue: .moving)) {}
        },
        component("ios.component.activity-button.attention") {
            IosActivityButton(IosActivityState(needsAttention: true)) {}
        },
        component("ios.component.activity-button.paused") {
            IosActivityButton(IosActivityState(queue: .paused)) {}
        },
        component("ios.component.activity-button.moving-attention") {
            IosActivityButton(IosActivityState(queue: .moving, needsAttention: true)) {}
        },
        component("ios.component.activity-button.paused-attention") {
            IosActivityButton(IosActivityState(queue: .paused, needsAttention: true)) {}
        },
    ]
}
