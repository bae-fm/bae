import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosErrorDetails` of a failure and its cause, whose lines fill the
    /// panel's width and stop before Copy.
    static let iosErrorDetailsScenes: [ShotScene] = [
        component("ios.component.error-details.default") {
            IosErrorDetails(
                "The library database could not be opened.\n"
                    + "store: open /var/mobile/Containers/Data/Application/Library/library.sqlite: disk I/O error"
            )
        }
    ]
}
