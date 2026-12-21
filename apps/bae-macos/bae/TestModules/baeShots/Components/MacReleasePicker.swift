import BaeKit
import SwiftUI

@testable import AlbumPage
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacReleasePicker` over two and three releases, with a speaker on the
    /// playing release in one scene.
    public static let macReleasePickerScenes: [ShotScene] = [
        releasePicker(
            "mac.component.release-picker.two-releases",
            ["CD", "LP"],
            shown: 0
        ),
        releasePicker(
            "mac.component.release-picker.three-releases",
            ["CD", "LP", "Remaster"],
            shown: 1
        ),
        releasePicker(
            "mac.component.release-picker.playing",
            ["CD", "LP"],
            shown: 0,
            currentReleaseIndex: 1
        ),
    ]

    private static func releasePicker(
        _ id: String,
        _ names: [String],
        shown: Int,
        currentReleaseIndex: Int? = nil
    ) -> ShotScene {
        component(id, width: 284, height: 60) {
            MacReleasePicker(
                detail: panelDetail(
                    releases: names,
                    shown: shown,
                    currentReleaseIndex: currentReleaseIndex
                ),
                onSelect: { _ in }
            )
            .frame(width: 284, alignment: .leading)
        }
    }
}
