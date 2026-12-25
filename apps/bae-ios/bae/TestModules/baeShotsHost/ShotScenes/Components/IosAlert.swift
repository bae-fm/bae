import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosAlert` over its dimmed screen: two buttons side by side, three
    /// stacked, two stacked, content under the message, and more content than
    /// the alert has room for.
    static let iosAlertScenes: [ShotScene] = [
        component("ios.component.alert.two-buttons") {
            IosAlert(
                Text("Remove library from this iPhone?"),
                message: Text("Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Remove"), preferred: true),
                ]
            )
        },
        component("ios.component.alert.stacked") {
            IosAlert(
                Text("Remove library from this iPhone?"),
                message: Text("Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text("Remove"), preferred: true),
                    IosAlertButton(Text("Show storage")),
                    IosAlertButton(Text("Cancel")),
                ]
            )
        },
        component("ios.component.alert.two-stacked") {
            IosAlert(
                Text("Remove library from this iPhone?"),
                message: Text("Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text("Remove"), preferred: true),
                    IosAlertButton(Text("Cancel")),
                ],
                stacked: true
            )
        },
        component("ios.component.alert.content") {
            IosAlert(
                Text("Remove library from this iPhone?"),
                message: Text("Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Remove"), preferred: true),
                ]
            ) {
                PreviewSlot("Content")
            }
        },
        component("ios.component.alert.long-content") {
            IosAlert(
                Text("Remove library from this iPhone?"),
                message: Text("Its files stay in the cloud."),
                isPresented: .constant(true),
                buttons: [
                    IosAlertButton(Text("Cancel")),
                    IosAlertButton(Text("Remove"), preferred: true),
                ]
            ) {
                ForEach(0..<8, id: \.self) { _ in
                    PreviewSlot("Content")
                }
            }
        },
    ]
}
