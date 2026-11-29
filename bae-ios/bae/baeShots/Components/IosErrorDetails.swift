import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosErrorDetails` of a failure and its cause.
    static let iosErrorDetailsScenes: [ShotScene] = [
        component("ios.component.error-details.default") {
            IosErrorDetails(
                "The sign-in settings file is missing.\nOAuthConfig: missing client id"
            )
        }
    ]
}
