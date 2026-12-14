import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacMatchCode`, one shot for each row of its preview.
    public static let macMatchCodeScenes: [ShotScene] = [
        // `MacMatchCode` with the line that says what this device waits for.
        component("mac.component.match-code.waiting", height: 110) {
            MacMatchCode(
                code: "412 778",
                waiting: "Waiting for your other device…"
            )
        },
        // `MacMatchCode`, the digits.
        component("mac.component.match-code.alone", height: 70) {
            MacMatchCode(code: "412 778")
        },
        component("mac.component.match-code.dialog", height: 110) {
            MacMatchCode(
                code: "412 778",
                dialog: true,
                waiting: "Waiting for your other device…"
            )
        },
    ]
}
