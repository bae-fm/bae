import BaeKit
import SwiftUI

@testable import MacComponents
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPortField` in a row, and with a port the server can't use.
    public static let macPortFieldScenes: [ShotScene] = [
        component("mac.component.port-field.port", height: 90) {
            ShotBox {
                LabeledContent("Port") {
                    MacPortField(value: "4533", onCommit: { _ in .stored })
                }
            }
        },
        component("mac.component.port-field.error", height: 100) {
            ShotBox {
                SettingsFieldRow(title: "Port") {
                    ProblemNote("Another app is using this port")
                } control: {
                    MacPortField(
                        value: "4533",
                        invalid: true,
                        onCommit: { _ in .stored }
                    )
                }
            }
        },
    ]
}
