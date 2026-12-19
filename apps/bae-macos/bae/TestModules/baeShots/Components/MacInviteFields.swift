import BaeKit
import BaeKitServices
import SwiftUI

@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacInviteFields` for each storage, with no sheet round them.
    public static let macInviteFieldsScenes: [ShotScene] = [
        inviteFields("mac.component.invite-fields.s3-their-key", .s3),
        inviteFields(
            "mac.component.invite-fields.s3-my-key",
            .s3,
            usesOwnKey: true
        ),
        inviteFields("mac.component.invite-fields.dropbox", .dropbox),
        inviteFields("mac.component.invite-fields.onedrive", .oneDrive),
        inviteFields("mac.component.invite-fields.icloud", .iCloud),
    ]

    /// The fields as the person who typed them sees them. The email field,
    /// or the access key ID field with the person's own key off, takes the
    /// keyboard as it appears, with the text the scene fills in, which AppKit
    /// selects; the capture puts the caret after it, as the board draws it.
    /// With the person's own key on, no field shows.
    private static func inviteFields(
        _ id: String,
        _ storage: InviteStorage,
        usesOwnKey: Bool = false
    ) -> ShotScene {
        component(
            id,
            width: 440,
            height: 400,
            isDrawn: { host in
                usesOwnKey || ShotStage.caretAfterTypedText(in: host.window)
            },
            view: {
                MacInviteFields(
                    storage: storage,
                    email: .constant("dan@example.com"),
                    accessKeyId: .constant("AKIAEXAMPLEKEY"),
                    secretAccessKey: .constant("abcdefghijkl"),
                    usesOwnKey: .constant(usesOwnKey),
                    role: .constant(.member),
                    lifetime: .constant(.sevenDays),
                    error: nil
                )
            }
        )
    }
}
