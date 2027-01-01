import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosInviteFields` for S3 with their key, with this device's key, for
    /// Dropbox and OneDrive, and for a library that a computer keeps. The fields start unfocused so the shot
    /// shows the role and lifetime rows.
    static let iosInviteFieldsScenes: [ShotScene] = [
        inviteFields("ios.component.invite-fields.s3-their-key", storage: .s3),
        inviteFields("ios.component.invite-fields.s3-my-key", storage: .s3, usesOwnKey: true),
        inviteFields("ios.component.invite-fields.dropbox", storage: .dropbox),
        inviteFields("ios.component.invite-fields.onedrive", storage: .oneDrive),
        inviteFields("ios.component.invite-fields.kept-on-a-computer", storage: .ownComputer),
    ]

    private static func inviteFields(
        _ id: String,
        storage: InviteStorage,
        usesOwnKey: Bool = false
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            ShotStage(InviteFieldsFixture(storage: storage, usesOwnKey: usesOwnKey))
        }
    }
}

private struct InviteFieldsFixture: View {
    let storage: InviteStorage
    let usesOwnKey: Bool

    @FocusState
    private var emailFocused: Bool
    @FocusState
    private var keyFocus: IosS3KeyField?

    var body: some View {
        IosInviteFields(
            storage: storage,
            email: .constant(storage == .s3 ? "" : "dan@example.com"),
            keyId: .constant("AKIAEXAMPLEKEY"),
            secret: .constant("abcdefghijklmnop"),
            usesOwnKey: .constant(usesOwnKey),
            role: .constant(.member),
            lifetime: .constant(.sevenDays),
            emailFocus: $emailFocused,
            keyFocus: $keyFocus
        )
    }
}
