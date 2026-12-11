import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDisclosure` closed and open, over two rows.
    static let iosDisclosureScenes: [ShotScene] = [
        component("ios.component.disclosure.closed") {
            disclosure(isOpen: false)
        },
        component("ios.component.disclosure.open") {
            disclosure(isOpen: true)
        },
    ]

    private static func disclosure(isOpen: Bool) -> some View {
        IosDisclosure(Text("Removed devices (2)"), startsOpen: isOpen) {
            IosRow(Text("Tablet"))
            IosRow(Text("Laptop"))
        }
    }
}
