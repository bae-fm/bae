import BaeKit
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacFormHeading`, a ruled heading over a part of a form.
    public static var macFormHeadingScenes: [ShotScene] {
        [
            component(
                "mac.component.form-heading.heading",
                width: 580,
                height: 50
            ) {
                MacFormHeading(title: "Release")
                    .frame(width: 480)
            }
        ]
    }
}
