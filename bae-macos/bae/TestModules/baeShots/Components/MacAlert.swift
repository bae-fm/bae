import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacAlert`, one shot for each row of its preview.
    public static let macAlertScenes: [ShotScene] = [
        alertScene("mac.component.alert.default", removeButtons()),
        alertScene(
            "mac.component.alert.primary-action",
            removeButtons(role: .regular)
        ),
        alertScene(
            "mac.component.alert.suppress",
            removeButtons(),
            suppression: .init(
                Text(verbatim: "Do not show this again"),
                isOn: .constant(false)
            )
        ),
        // A label wider than half the row stacks the two buttons, the
        // default on top.
        alertScene(
            "mac.component.alert.label-too-wide",
            removeButtons(label: "Remove from this Mac only")
        ),
    ]

    /// The alert's action, `label` in `role`, then Cancel.
    private static func removeButtons(
        label: String = "Remove",
        role: MacAlertButton.Role = .destructive
    ) -> [MacAlertButton] {
        [
            MacAlertButton(Text(verbatim: label), role: role),
            MacAlertButton(Text(verbatim: "Cancel"), role: .cancel),
        ]
    }

    private static func alertScene(
        _ id: String,
        _ buttons: [MacAlertButton],
        suppression: MacAlertWords.Suppression? = nil
    ) -> ShotScene {
        component(id, width: 600, height: 240) {
            alertOver(
                height: 240,
                MacAlertWords(
                    Text(verbatim: "Remove library from this Mac?"),
                    message: Text(
                        verbatim:
                            "The library will remain in the cloud and on your other devices."
                    ),
                    suppression: suppression
                ),
                buttons
            )
        }
    }

    /// An alert hung where `OverWindow` hangs one, under the top of a window
    /// background `height` tall.
    private static func alertOver(
        height: CGFloat,
        _ words: MacAlertWords,
        _ buttons: [MacAlertButton]
    ) -> some View {
        ZStack(alignment: .top) {
            Rectangle().fill(Theme.background)
            // The dimming the window shows behind an alert, as the board draws it.
            Theme.scrim
            MacAlert(words, buttons: buttons)
                .sheetFace()
                .padding(.top, OverWindow.hangs)
        }
        .frame(height: height)
    }
}
