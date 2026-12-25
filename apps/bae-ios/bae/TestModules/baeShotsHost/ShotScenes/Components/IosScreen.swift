import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosScreen` holding the preview's slot: its title large and inline,
    /// under an alert, with the keyboard up, and with a pull-down button at
    /// the bar's end, and scrolled to the content's foot. Each row but the keyboard's draws the screen 420
    /// points tall, between the status bar and the home indicator as a whole
    /// screen draws it.
    static var iosScreenScenes: [ShotScene] {
        [
            ShotScene(id: "ios.component.screen.large-title", frame: .component) {
                ShotStage(
                    asScreen:
                        IosScreen(Text("Storage"), large: true, back: Text("Settings")) {
                            PreviewSlot("The screen’s content")
                        }
                )
            },
            ShotScene(id: "ios.component.screen.inline-title", frame: .component) {
                ShotStage(
                    asScreen:
                        IosScreen(Text("Storage"), back: Text("Settings")) {
                            PreviewSlot("The screen’s content")
                        }
                )
            },
            ShotScene(id: "ios.component.screen.alert", frame: .component) {
                ShotStage(
                    asScreen:
                        IosScreen(Text("Storage"), back: Text("Settings")) {
                            PreviewSlot("The screen’s content")
                        }
                        .overlay {
                            IosAlert(
                                String(localized: "Remove library from this iPhone?"),
                                message: String(localized: "Its files stay in the cloud."),
                                isPresented: .constant(true),
                                buttons: [
                                    IosAlertButton(String(localized: "Cancel")),
                                    IosAlertButton(String(localized: "Remove"), preferred: true),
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
            // A scroll view scrolled to its foot: the content's end is at the foot
            // of the screen.
            ShotScene(id: "ios.component.screen.scrolled", frame: .component) {
                ShotStage(
                    asScreen:
                        IosScreen(Text("Storage"), back: Text("Settings")) {
                            VStack(spacing: 0) {
                                Spacer(minLength: 0)
                                PreviewSlot("The screen’s content")
                            }
                        }
                )
            },
            ShotScene(id: "ios.component.screen.menu", frame: .component) {
                ShotStage(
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
}
