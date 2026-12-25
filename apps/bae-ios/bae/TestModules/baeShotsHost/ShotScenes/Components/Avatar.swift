import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `Avatar`: a person's initials, and their picture.
    static var avatarScenes: [ShotScene] {
        [
            component("ios.component.avatar.initials") {
                Avatar(initials: "MQ", picture: nil, size: 32)
                    .background(Theme.surfaceElevated)
            },
            pictured("ios.component.avatar.picture") {
                Avatar(initials: "MQ", picture: (person: "Mara Quill", version: "1"), size: 32)
                    .background(Theme.surfaceElevated)
            },
        ]
    }
}
