import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosNavBar`: its title inline and large, and an action at its end.
    static let iosNavBarScenes: [ShotScene] = [
        component("ios.component.nav-bar.inline-title") {
            IosNavBar(Text("Storage"), back: Text("Settings"))
        },
        component("ios.component.nav-bar.large-title") {
            IosNavBar(Text("Storage"), large: true, back: Text("Settings"))
        },
        component("ios.component.nav-bar.trailing") {
            IosNavBar(Text("Storage"), back: Text("Settings")) {
                IosButton(Text("Edit"), kind: .plain) {}
            }
        },
    ]
}
