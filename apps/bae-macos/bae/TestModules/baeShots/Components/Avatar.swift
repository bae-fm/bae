import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `Avatar`: a person's initials, and their picture.
    public static let avatarScenes: [ShotScene] = [
        component("mac.component.avatar.initials", height: 48) {
            Avatar(initials: "MQ", size: 32)
        },
        component(
            "mac.component.avatar.picture",
            height: 48,
            images: ImageStore(fetchAvatarBytes: {
                try BoardArtwork.personData(named: $0)
            })
        ) {
            Avatar(
                initials: "MQ",
                picture: (person: "Mara", version: "1"),
                size: 32
            )
        },
    ]
}
