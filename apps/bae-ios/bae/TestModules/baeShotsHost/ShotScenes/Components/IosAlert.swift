import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosAlert` over its dimmed screen: two buttons side by side, three
    /// stacked, two stacked, content under the message, more content than
    /// the alert has room for, and the removal's question for a library that a
    /// computer keeps, which answers or not.
    static let iosAlertScenes: [ShotScene] = [
        component("ios.component.alert.two-buttons") {
            IosAlert(
                String(localized: "Remove library from this iPhone?"),
                message: String(localized: "Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(String(localized: "Cancel")),
                    IosAlertButton(String(localized: "Remove"), preferred: true),
                ]
            )
        },
        component("ios.component.alert.stacked") {
            IosAlert(
                String(localized: "Remove library from this iPhone?"),
                message: String(localized: "Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(String(localized: "Remove"), preferred: true),
                    IosAlertButton(String(localized: "Show storage")),
                    IosAlertButton(String(localized: "Cancel")),
                ]
            )
        },
        component("ios.component.alert.two-stacked") {
            IosAlert(
                String(localized: "Remove library from this iPhone?"),
                message: String(localized: "Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(String(localized: "Not yet")),
                    IosAlertButton(String(localized: "I cut off this device"), preferred: true),
                ]
            )
        },
        component("ios.component.alert.content") {
            IosAlert(
                String(localized: "Remove library from this iPhone?"),
                message: String(localized: "Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(String(localized: "Cancel")),
                    IosAlertButton(String(localized: "Remove"), preferred: true),
                ]
            ) {
                PreviewSlot("Content")
            }
        },
        component("ios.component.alert.long-content") {
            IosAlert(
                String(localized: "Remove library from this iPhone?"),
                message: String(localized: "Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(String(localized: "Cancel")),
                    IosAlertButton(String(localized: "Remove"), preferred: true),
                ]
            ) {
                ForEach(0..<8, id: \.self) { _ in
                    PreviewSlot("Content")
                }
            }
        },
        component("ios.component.alert.on-a-computer-remove") {
            removal(message: KeptLibraryWords.remains(on: BoardSync.computer))
        },
        component("ios.component.alert.on-a-computer-remove-no-answer") {
            removal(
                message: String(
                    localized:
                        "\(BoardSync.computer) does not answer. bae will remove the library from this iPhone, which stays in the library’s list of devices."
                )
            )
        },
    ]

    /// The question before a library goes from this iPhone.
    private static func removal(message: String) -> some View {
        IosAlert(
            String(localized: "Remove library from this iPhone?"),
            message: message,
            isPresented: .constant(true),
            buttons: [
                IosAlertButton(String(localized: "Cancel")),
                IosAlertButton(String(localized: "Remove"), preferred: true),
            ]
        )
    }
}
