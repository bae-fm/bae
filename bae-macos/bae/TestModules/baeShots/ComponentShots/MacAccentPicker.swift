import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacAccentPicker`, one shot for each row of its preview.
    public static let macAccentPickerScenes: [ShotScene] = [
        component("mac.component.accent-picker.resting", height: 60) {
            MacAccentPicker(selected: .pink, onSelect: { _ in })
        }
    ]
}
