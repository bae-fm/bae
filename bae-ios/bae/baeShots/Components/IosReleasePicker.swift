import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosReleasePicker`: two releases, the first shown.
    static let iosReleasePickerScenes: [ShotScene] = [
        component("ios.component.release-picker.default") {
            IosReleasePicker(releases: ["CD", "LP · 2014 reissue"], shown: 0) { _ in }
        }
    ]
}
