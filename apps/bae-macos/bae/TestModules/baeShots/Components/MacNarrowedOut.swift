import BaeKit
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macNarrowedOutScenes: [ShotScene] = [
        narrowedOutScene(
            "mac.component.narrowed-out.closed",
            isExpanded: false
        ),
        narrowedOutScene("mac.component.narrowed-out.shown", isExpanded: true),
    ]

    private static func narrowedOutScene(
        _ id: String,
        isExpanded: Bool
    ) -> ShotScene {
        component(id, width: 344, height: 40) {
            MacNarrowedOut(
                count: 3,
                isExpanded: .constant(isExpanded)
            )
        }
    }
}
