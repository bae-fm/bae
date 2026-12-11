import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacContentUnavailable`, one shot for each row of its preview.
    public static let macContentUnavailableScenes: [ShotScene] = [
        component(
            "mac.component.content-unavailable.default",
            page: true,
            height: 200
        ) {
            MacContentUnavailable(title: "Composers")
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    ]
}
