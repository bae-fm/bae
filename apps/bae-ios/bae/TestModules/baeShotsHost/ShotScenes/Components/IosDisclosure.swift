import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosDisclosure` closed and open, over two rows.
    static var iosDisclosureScenes: [ShotScene] {
        [
            component("ios.component.disclosure.closed") {
                disclosure(open: false)
            },
            component("ios.component.disclosure.open") {
                disclosure(open: true)
            },
        ]
    }

    private static func disclosure(open: Bool) -> some View {
        IosDisclosure(Text("Removed devices (2)"), isExpanded: .constant(open)) {
            IosRow(Text("Tablet"))
            IosRow(Text("Laptop"))
        }
    }
}
