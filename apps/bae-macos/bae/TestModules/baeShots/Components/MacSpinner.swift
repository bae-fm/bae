import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSpinner`, alone and with words.
    public static let macSpinnerScenes: [ShotScene] = [
        component("mac.component.spinner.alone", height: 50) {
            MacSpinner()
        },
        component("mac.component.spinner.with-words", height: 50) {
            MacSpinner("Looking for receivers…")
        },
    ]
}
