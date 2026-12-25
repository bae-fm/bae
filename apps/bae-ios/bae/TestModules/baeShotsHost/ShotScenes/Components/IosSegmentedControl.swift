import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosSegmentedControl`: at its own width, across 370 points, and across
    /// them with labels that do not fit.
    static var iosSegmentedControlScenes: [ShotScene] {
        [
            component("ios.component.segmented-control.default") {
                IosSegmentedControl(
                    Text("Role"),
                    options: ["Member", "Admin"],
                    selection: "Member",
                    onSelect: { _ in }
                ) { Text($0) }
            },
            component("ios.component.segmented-control.wide") {
                IosSegmentedControl(
                    Text("Role"),
                    options: ["Member", "Admin"],
                    selection: "Member",
                    onSelect: { _ in },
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
                    selection: "First pressing",
                    onSelect: { _ in },
                    wide: true
                ) { Text($0) }
                .frame(width: 370)
                .frame(maxWidth: .infinity, alignment: .leading)
            },
        ]
    }
}
