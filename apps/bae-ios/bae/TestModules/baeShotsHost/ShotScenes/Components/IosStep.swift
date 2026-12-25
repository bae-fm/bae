import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosStep` on the join's screen, between the status bar and the home
    /// indicator, over the preview's slot: centred, and at the top.
    static let iosStepScenes: [ShotScene] = [
        step("ios.component.step.centred", top: false),
        step("ios.component.step.top", top: true),
    ]

    private static func step(_ id: String, top: Bool) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            ShotStage(
                asScreen: IosScreen(Text("Join"), back: Text("Libraries")) {
                    IosStep(
                        String(localized: "You are invited to Home music"),
                        text: String(localized: "Everyone in the library sees this name."),
                        top: top
                    ) {
                        PreviewSlot("Content")
                    }
                }
            )
        }
    }
}
