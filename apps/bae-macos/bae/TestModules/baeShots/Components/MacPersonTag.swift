import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPersonTag` as a history row ends in it, and as a playlist header's
    /// owner line.
    public static let macPersonTagScenes: [ShotScene] = [
        personTag("mac.component.person-tag.resting"),
        personTag("mac.component.person-tag.strong", strong: true),
    ]

    private static func personTag(_ id: String, strong: Bool = false)
        -> ShotScene
    {
        component(id, height: 40) {
            MacPersonTag(
                person: BridgeMemberRef(
                    member: "person-ana",
                    name: "Ana",
                    initials: "A",
                    avatarVersion: nil
                ),
                strong: strong
            )
        }
    }
}
