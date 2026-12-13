import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDisclosure` closed and open, over two rows.
    static let iosDisclosureScenes: [ShotScene] = [
        component("ios.component.disclosure.closed") {
            disclosure
        },
        ShotScene(
            id: "ios.component.disclosure.open",
            frame: .component,
            taps: "Removed devices (2)"
        ) {
            ShotStage(disclosure)
        },
    ]

    private static var disclosure: some View {
        IosDisclosure(Text("Removed devices (2)")) {
            IosRow(Text("Tablet"))
            IosRow(Text("Laptop"))
        }
    }
}
