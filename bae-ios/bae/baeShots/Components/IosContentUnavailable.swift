import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosContentUnavailable`: its sentence alone, and with its actions.
    static let iosContentUnavailableScenes: [ShotScene] = [
        component("ios.component.content-unavailable.default") {
            IosContentUnavailable(Text("No albums yet"))
        },
        component("ios.component.content-unavailable.actions") {
            IosContentUnavailable(Text("No albums yet")) {
                PreviewSlot("Actions")
            }
        },
    ]
}
