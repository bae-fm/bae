import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosButton`: its kinds, red, off, and large across its space.
    static var iosButtonScenes: [ShotScene] {
        [
            component("ios.component.button.filled") {
                IosButton(Text("Set up")) {}
            },
            component("ios.component.button.tinted") {
                IosButton(Text("Set up"), kind: .tinted) {}
            },
            component("ios.component.button.plain") {
                IosButton(Text("Set up"), kind: .plain) {}
            },
            component("ios.component.button.neutral") {
                IosButton(Text("Set up"), kind: .neutral) {}
            },
            component("ios.component.button.destructive") {
                IosButton(Text("Set up"), kind: .tinted, destructive: true) {}
            },
            component("ios.component.button.off") {
                IosButton(Text("Set up"), off: true) {}
            },
            component("ios.component.button.large") {
                IosButton(Text("Set up"), large: true) {}
                    .padding(ThemeSpace.edge)
            },
        ]
    }
}
