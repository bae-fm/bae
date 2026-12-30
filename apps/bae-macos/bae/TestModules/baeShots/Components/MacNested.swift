import BaeKit
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacNested`: the Discogs key's field and the notice about it, under
    /// the switch they belong to.
    public static let macNestedScenes: [ShotScene] = [
        component(
            "mac.component.nested.field-and-notice",
            width: 580,
            height: 220,
            isDrawn: ShotStage.leaveField(in:)
        ) {
            ShotBox {
                SettingToggleRow(
                    title: "Search Discogs",
                    isOn: true,
                    set: { _ in }
                )
                MacNested {
                    DiscogsSettingsContent(
                        draft: .constant(""),
                        hasOwnRow: false,
                        status: .rejected,
                        isValidating: false,
                        wasRejected: false,
                        saveError: nil,
                        readError: nil,
                        onSave: {},
                        onRecheck: {}
                    )
                }
            }
        }
    ]
}
