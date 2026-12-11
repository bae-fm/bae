import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacFormField`, one shot for each row of its preview: a label over a
    /// control, with a note under the control.
    public static let macFormFieldScenes: [ShotScene] = [
        formField("mac.component.form-field.default", note: nil),
        formField(
            "mac.component.form-field.note",
            note: Text("Only you see this playlist.")
        ),
    ]

    private static func formField(_ id: String, note: Text?) -> ShotScene {
        component(id, height: 110) {
            MacFormField("Who sees it", note: note) {
                // The preview's slot, which is as wide as its word.
                PreviewSlot("Control")
                    .fixedSize()
                    .accessibilityHidden(true)
            }
            .frame(width: 388, alignment: .leading)
        }
    }
}
