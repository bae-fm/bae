import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosScreen` holding the preview's slot: its title large and inline,
    /// under an alert, with the keyboard up, and with a pull-down button at
    /// the bar's end. Each row but the keyboard's draws the screen 420
    /// points tall, between the status bar and the home indicator as a whole
    /// screen draws it.
    static let iosScreenScenes: [ShotScene] = [
        ShotScene(id: "ios.component.screen.large-title", frame: .component) {
            try ShotStage(
                asScreen:
                    IosScreen(Text("Storage"), large: true, back: Text("Settings")) {
                        PreviewSlot("The screen’s content")
                    }
            )
        },
        ShotScene(id: "ios.component.screen.inline-title", frame: .component) {
            try ShotStage(
                asScreen:
                    IosScreen(Text("Storage"), back: Text("Settings")) {
                        PreviewSlot("The screen’s content")
                    }
            )
        },
        ShotScene(id: "ios.component.screen.alert", frame: .component) {
            try ShotStage(
                asScreen:
                    IosScreen(Text("Storage"), back: Text("Settings")) {
                        PreviewSlot("The screen’s content")
                    }
                    .overlay {
                        IosAlert(
                            Text("Remove library from this iPhone?"),
                            message: Text("Its files stay in the cloud."),
                            isPresented: .constant(true),
                            buttons: [
                                IosAlertButton(Text("Cancel")),
                                IosAlertButton(Text("Remove"), preferred: true),
                            ]
                        )
                    }
            )
        },
        // The whole screen, which the system fits above its keyboard once
        // the field in the slot has the focus.
        ShotScene(id: "ios.component.screen.keyboard") {
            ShotStage(
                focusing: IosScreen(Text("Storage"), back: Text("Settings")) {
                    PreviewSlot("The screen’s content", editable: true)
                        .shotFocused()
                }
            )
        },
        ShotScene(id: "ios.component.screen.menu", frame: .component) {
            try ShotStage(
                asScreen:
                    IosScreen(Text("Storage"), back: Text("Settings")) {
                        IosPullDownButton(Text("Everyone")) {
                            Button("Everyone") {}
                            Button("Ana") {}
                            Button("Ben") {}
                        }
                    } content: {
                        PreviewSlot("The screen’s content")
                    }
            )
        },
    ]
}
