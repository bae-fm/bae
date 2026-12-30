import BaeKit
import SwiftUI

@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacGripRow`, one shot for each row of its preview.
    public static let macGripRowScenes: [ShotScene] = [
        gripRows("mac.component.grip-row.in-a-list", canChange: true),
        gripRows("mac.component.grip-row.switch-held", canChange: false),
    ]

    /// Two rows of the MusicBrainz list, the first's switch held where
    /// `canChange` is false.
    private static func gripRows(_ id: String, canChange: Bool) -> ShotScene {
        component(id, width: 580, height: 140) {
            ShotBox {
                gripRow(
                    "bae mirror",
                    note: "Updated twice a week.",
                    isOn: true,
                    canChange: canChange
                )
                gripRow(
                    "musicbrainz.org",
                    note: "Has the newest releases, but can be slow.",
                    isOn: false,
                    canChange: true
                )
            }
        }
    }

    private static func gripRow(
        _ title: String,
        note: LocalizedStringKey,
        isOn: Bool,
        canChange: Bool
    ) -> some View {
        MacGripRow(
            title: title,
            note: note,
            list: "MusicBrainz",
            isOn: isOn,
            canChange: canChange,
            set: { _ in },
            move: { _ in },
            drag: { NSItemProvider() },
            below: {}
        )
    }
}
