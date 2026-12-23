import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacDisclosure` in a settings form.
    public static let macDisclosureScenes: [ShotScene] = [
        component("mac.component.disclosure.closed", height: 90) {
            ShotForm {
                MacDisclosure(isExpanded: .constant(false)) {
                } label: {
                    Text("Advanced")
                }
            }
        },
        component("mac.component.disclosure.open", height: 170) {
            ShotForm {
                MacDisclosure(isExpanded: .constant(true)) {
                    MacRow("Bit depth") {
                        MacPopUpButton("Bit depth", selection: .constant(16)) {
                            MacPopUpOption(verbatim: "16-bit", value: 16)
                        }
                        .fixedSize()
                    }
                    SettingToggleRow(
                        title: "Keep the pregap",
                        isOn: false,
                        set: { _ in }
                    )
                } label: {
                    Text("Advanced")
                }
            }
        },
    ]
}
