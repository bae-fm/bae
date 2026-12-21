import SwiftUI

@testable import LibraryKit
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macPlaceholderTitleScenes: [ShotScene] = [
        component(
            "mac.component.placeholder-title.title",
            width: 842,
            height: 240
        ) {
            PlaceholderTitle("Composers")
        }
    ]
}
