import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosInviteFields` for S3 with their key, with this device's key, and
    /// for Dropbox and OneDrive, the caret in the first field.
    static let iosInviteFieldsScenes: [ShotScene] = [
        inviteFields("ios.component.invite-fields.s3-their-key", storage: .s3),
        inviteFields("ios.component.invite-fields.s3-my-key", storage: .s3, usesOwnKey: true),
        inviteFields("ios.component.invite-fields.dropbox", storage: .dropbox),
        inviteFields("ios.component.invite-fields.onedrive", storage: .oneDrive),
    ]

    private static func inviteFields(
        _ id: String,
        storage: InviteStorage,
        usesOwnKey: Bool = false
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let fields = IosInviteFields(
                storage: storage,
                email: .constant(storage == .s3 ? "" : "dan@example.com"),
                keyId: .constant("AKIAEXAMPLEKEY"),
                secret: .constant("abcdefghijklmnop"),
                usesOwnKey: .constant(usesOwnKey),
                role: .constant(.member),
                lifetime: .constant(.sevenDays)
            )
            // This device's key has no field to hold the caret.
            return usesOwnKey ? ShotStage(fields) : ShotStage(focusing: fields)
        }
    }
}
