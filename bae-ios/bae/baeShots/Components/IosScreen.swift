import SwiftUI
import UIKit

@testable import baeViews

extension ShotScene {
    /// `IosScreen` holding the preview's slot: its title large and inline,
    /// under an alert, with the keyboard up, and with a pull-down button at
    /// the bar's end. Each row but the keyboard's draws the screen 420
    /// points tall, under the status bar as the screen's top draws it.
    static let iosScreenScenes: [ShotScene] = [
        ShotScene(id: "ios.component.screen.large-title", frame: .component) {
            try underStatusBar {
                IosScreen(Text("Storage"), large: true, back: Text("Settings")) {
                    PreviewSlot("The screen’s content")
                }
            }
        },
        ShotScene(id: "ios.component.screen.inline-title", frame: .component) {
            try underStatusBar {
                IosScreen(Text("Storage"), back: Text("Settings")) {
                    PreviewSlot("The screen’s content")
                }
            }
        },
        ShotScene(id: "ios.component.screen.alert", frame: .component) {
            try underStatusBar {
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
            }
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
            try underStatusBar {
                IosScreen(Text("Storage"), back: Text("Settings")) {
                    IosPullDownButton(Text("Everyone")) {
                        Button("Everyone") {}
                        Button("Ana") {}
                        Button("Ben") {}
                    }
                } content: {
                    PreviewSlot("The screen’s content")
                }
            }
        },
    ]

    /// `screen` drawn below the status bar's height, which a component
    /// scene, drawn in the middle of the screen, does not get from the
    /// window as the app's screens do.
    private static func underStatusBar<Screen: View>(
        _ screen: () -> Screen
    ) throws -> ShotStage {
        let height = UIApplication.shared.connectedScenes
            .compactMap { ($0 as? UIWindowScene)?.statusBarManager }
            .map(\.statusBarFrame.height)
            .max()
        guard let height, height > 0 else { throw NoStatusBar() }
        return ShotStage(screen().safeAreaPadding(.top, height))
    }
}

/// The app's window scene reports no status bar to draw a screen under.
private struct NoStatusBar: Error, CustomStringConvertible {
    var description: String {
        "the window scene reports no status bar height"
    }
}
