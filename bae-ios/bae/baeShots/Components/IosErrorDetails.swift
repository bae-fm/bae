import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosErrorDetails` of a failure and its cause, and of a cause whose
    /// lines fill the panel's width and stop before Copy.
    static let iosErrorDetailsScenes: [ShotScene] = [
        component("ios.component.error-details.default") {
            IosErrorDetails(
                "The sign-in settings file is missing.\nOAuthConfig: missing client id"
            )
        },
        component("ios.component.error-details.long-lines") {
            IosErrorDetails(
                "The library database could not be opened.\n"
                    + "store: open /var/mobile/Containers/Data/Application/Library/library.sqlite: disk I/O error"
            )
        },
    ]
}
