import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosInvite` while sync shares the library, while it waits for this
    /// device to be online, with the code, and while sync holds the invite.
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
                // Verbatim, as the app interpolates the invite's address, which
                // Markdown would otherwise turn into a link.
                stage: .waiting(
                    message: Text(verbatim: "Sharing the library with dan@example.com…")
                ),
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
        component("ios.component.invite.held") {
            IosInvite(
                stage: .held(why: Text(verbatim: "Cloud request failed"), details: {}),
                onCancel: {},
                extra: {}
            )
        },
    ]
}
