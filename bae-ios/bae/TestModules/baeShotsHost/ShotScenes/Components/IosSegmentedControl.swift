import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSegmentedControl`: at its own width, across 370 points, and across
    /// them with labels that do not fit.
    static let iosSegmentedControlScenes: [ShotScene] = [
        component("ios.component.segmented-control.default") {
            IosSegmentedControl(
                Text("Role"),
                options: ["Member", "Admin"],
                selection: .constant("Member")
            ) { Text($0) }
        },
        component("ios.component.segmented-control.wide") {
            IosSegmentedControl(
                Text("Role"),
                options: ["Member", "Admin"],
                selection: .constant("Member"),
                wide: true
            ) { Text($0) }
            .frame(width: 370)
            .frame(maxWidth: .infinity, alignment: .leading)
        },
        component("ios.component.segmented-control.wide-labels-too-long") {
            IosSegmentedControl(
                Text("Release"),
                options: [
                    "First pressing",
                    "Twentieth anniversary remaster",
                    "Expanded edition",
                ],
                selection: .constant("First pressing"),
                wide: true
            ) { Text($0) }
            .frame(width: 370)
            .frame(maxWidth: .infinity, alignment: .leading)
        },
    ]
}
