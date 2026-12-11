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
                // The choice as a settings sheet draws it: a button round
                // the radio in its row, and one radio button for VoiceOver
                // over it.
                Button {
                } label: {
                    MacRadio(
                        title: Text("iCloud"),
                        note: note.map { Text($0) },
                        checked: checked
                    )
                    .placedInRow(RowMetrics.placement)
                }
                .buttonStyle(.accentPlain)
                .accessibilityHidden(true)
                .overlay {
                    MacRadioAccessibility(
                        label: note.map { "iCloud \($0)" } ?? "iCloud",
                        selected: checked
                    ) {}
                }
                // The row places itself, as the settings sheet's does.
                .containerValue(\.placesItselfInRow, true)
            }
        }
    }
}
