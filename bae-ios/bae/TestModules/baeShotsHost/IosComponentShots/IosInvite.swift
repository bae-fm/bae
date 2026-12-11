import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosInvite` while sync shares the library, while it waits for this
    /// device to be online, and with the code.
    static let iosInviteScenes: [ShotScene] = [
        component("ios.component.invite.sharing") {
            IosInvite(
                stage: .sharing(message: "Sharing the library with dan@example.com…"),
                onCancel: {},
                extra: {}
            )
        },
        component("ios.component.invite.waiting") {
            IosInvite(
                stage: .waiting(message: Text("Sharing the library with dan@example.com…")),
                onCancel: {},
                extra: {}
            )
        },
        component("ios.component.invite.code") {
            IosInvite(
                stage: .code("CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"),
                onCancel: {},
                extra: {}
            )
        },
    ]
}
