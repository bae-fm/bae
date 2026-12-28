import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosActivityButton` in each of its looks.
    static let iosActivityButtonScenes: [ShotScene] = [
        component("ios.component.activity-button.moving") {
            IosActivityButton(IosActivityState(mark: .spinner)) {}
        },
        component("ios.component.activity-button.attention") {
            IosActivityButton(IosActivityState(needsAttention: true)) {}
        },
        component("ios.component.activity-button.paused") {
            IosActivityButton(IosActivityState(mark: .pause)) {}
        },
        component("ios.component.activity-button.moving-attention") {
            IosActivityButton(IosActivityState(mark: .spinner, needsAttention: true)) {}
        },
    ]
}
