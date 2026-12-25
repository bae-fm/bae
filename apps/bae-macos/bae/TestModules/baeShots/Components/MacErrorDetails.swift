import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacErrorDetails`, one shot for each row of its preview.
    public static var macErrorDetailsScenes: [ShotScene] {
        [
            component(
                "mac.component.error-details.causes",
                width: 320,
                height: 48
            ) {
                MacErrorDetails(
                    detail: "The sign-in settings file is missing.",
                    excerpt:
                        "The sign-in settings file is missing.\nOAuthConfig: missing client id"
                )
                .frame(width: 320, alignment: .leading)
            }
        ]
    }
}
