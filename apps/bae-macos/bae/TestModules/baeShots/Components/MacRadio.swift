import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacRadio`, checked and not, and with no note.
    public static let macRadioScenes: [ShotScene] = [
        radio("mac.component.radio.checked", note: "Your Apple Account."),
        radio(
            "mac.component.radio.unchecked",
            note: "Your Apple Account.",
            checked: false
        ),
        radio("mac.component.radio.no-note"),
    ]

    private static func radio(
        _ id: String,
        note: String? = nil,
        checked: Bool = true
    ) -> ShotScene {
        component(id, width: 580, height: 100) {
            ShotBox {
                // The choice as a settings sheet draws it.
                MacRadioRow(
                    words: .init(
                        title: Text("iCloud"),
                        note: note.map { Text($0) },
                        accessibilityLabel: note.map { "iCloud \($0)" }
                            ?? "iCloud"
                    ),
                    checked: checked
                ) {}
            }
        }
    }
}
