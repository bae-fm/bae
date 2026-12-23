import BaeKit
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacInfoTip`, one shot for each row of its preview.
    public static let macInfoTipScenes: [ShotScene] = [
        component("mac.component.info-tip.after-a-row-name", height: 90) {
            ShotBox {
                SettingToggleRow(
                    title: "Search Discogs",
                    isOn: false,
                    set: { _ in }
                ) {
                    DiscogsInfoTip()
                }
            }
        }
    ]
}
