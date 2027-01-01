import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The Sync page's boards (`mac.settings.sync.*`) that show what sync
    /// waits on or why its cloud home isn't shown: sync waiting, the setup
    /// that ended undone, a cloud home that couldn't be read, and the
    /// restore code shown. Each shows the whole Settings window, as the
    /// boards draw it: the sidebar with Library chosen, and the page over the
    /// Library pane.
    static var syncSettingsScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.settings.sync.pending",
                size: CGSize(width: 690, height: 820),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    syncSettingsWindow(
                        MacSettingsLibraryPreviewFixture(
                            storage: PreviewData.previewDropboxStorage
                        ),
                        shown: dropboxAskedToWait
                    )
                )
            },
            ShotScene(
                id: "mac.settings.sync.setup-undone",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    syncSettingsWindow(
                        MacSettingsLibraryPreviewFixture(storage: nil),
                        shown: .fixtureNotSynced,
                        undoneSetup: BridgeUndoneStorageSetup(
                            operation: 1,
                            error: BridgeError.Diagnostic(
                                category: .storageSetupUndone,
                                detail: "the setup was stopped partway"
                            )
                        )
                    )
                )
            },
            ShotScene(
                id: "mac.settings.sync.code-shown",
                size: CGSize(width: 690, height: 600),
                frame: .window(title: "Settings", titleBar: .hidden)
            ) {
                ShotStage(
                    syncSettingsWindow(
                        MacSettingsLibraryPreviewFixture(
                            storage: PreviewData.previewDropboxStorage
                        ),
                        shown: .fixtureSynced,
                        restoreCode: .shown(PreviewData.restoreCodeShare)
                    )
                )
            },
        ] + providerScenes + s3KeyScenes
    }

    /// The Sync page of a library synced over Dropbox, OneDrive or iCloud
    /// (`mac.settings.sync.<provider>`), and signed out of Dropbox or
    /// iCloud (`mac.settings.sync.signed-out-<provider>`).
    private static let providerScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.sync.dropbox",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            providerPage(
                PreviewData.previewDropboxStorage
            )
        },
        ShotScene(
            id: "mac.settings.sync.onedrive",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            providerPage(
                oneDriveStorage
            )
        },
        ShotScene(
            id: "mac.settings.sync.icloud",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            providerPage(
                iCloudStorage
            )
        },
        ShotScene(
            id: "mac.settings.sync.signed-out-dropbox",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            providerPage(
                PreviewData.previewDropboxStorage,
                shown: signedOutOfDropbox
            )
        },
        ShotScene(
            id: "mac.settings.sync.signed-out-icloud",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            providerPage(
                iCloudStorage,
                shown: signedOutOfICloud
            )
        },
    ]

    /// The Sync page of a library synced to `storage`.
    @MainActor
    private static func providerPage(
        _ storage: BridgeStorageLocation,
        shown: BridgeSyncShown = .fixtureSynced
    ) -> ShotStage {
        ShotStage(
            syncSettingsWindow(
                MacSettingsLibraryPreviewFixture(storage: storage),
                shown: shown
            )
        )
    }

    /// The OneDrive folder the boards draw.
    private static let oneDriveStorage = BridgeStorageLocation.oneDrive(
        driveId: "drive-1",
        folderId: "folder-1",
        accountLabel: "name@example.com",
        folderLabel: BridgeFolderLabel(
            name: "Music Library",
            webUrl: "https://onedrive.live.com/?id=folder-1"
        )
    )

    private static let iCloudStorage = BridgeStorageLocation.cloudKit(
        container: "iCloud.fm.bae",
        owner: "owner-1",
        zone: "library-1"
    )

    /// Signed out of Dropbox, three days after the last sync.
    private static let signedOutOfDropbox = BridgeSyncShown(
        status: BridgeMessage(
            key: "core.sync.status.signed_out_dropbox",
            args: []
        ),
        shortStatus: BridgeMessage(
            key: "core.sync.status.signed_out",
            args: []
        ),
        tone: .warning,
        cause: .signedOut(provider: .dropbox),
        fix: .signIn(provider: .dropbox),
        lastSynced: ShotClock.moment(secondsAgo: 3 * 86_400)
    )

    /// Signed out of iCloud, three days after the last sync.
    private static let signedOutOfICloud = BridgeSyncShown(
        status: BridgeMessage(
            key: "core.sync.status.signed_out_icloud",
            args: []
        ),
        shortStatus: BridgeMessage(
            key: "core.sync.status.signed_out",
            args: []
        ),
        tone: .warning,
        cause: .iCloudAccountRefused,
        fix: .openSystemSettings,
        lastSynced: ShotClock.moment(secondsAgo: 3 * 86_400)
    )

    /// The Sync page of an S3 library (`mac.settings.sync.s3`,
    /// `mac.settings.sync.signed-out-s3` and
    /// `mac.settings.sync.s3-key-replaced`): its key's id with Replace key…,
    /// and the line after a saved key. Then the S3 key sheet over it
    /// (`mac.settings.sync.s3-replace-key-*` and
    /// `mac.settings.sync.signed-out-s3-sign-in`): empty, typed, checking
    /// the key, and refused.
    private static let s3KeyScenes: [ShotScene] = [
        ShotScene(
            id: "mac.settings.sync.s3",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3Page(key: "AKIA4EXAMPLEOLD")
        },
        ShotScene(
            id: "mac.settings.sync.signed-out-s3",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3Page(key: "AKIA4EXAMPLEOLD", shown: signedOutOfS3)
        },
        ShotScene(
            id: "mac.settings.sync.s3-key-replaced",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3Page(
                key: "AKIA4EXAMPLENEW",
                keyReplacement: S3KeyReplacement(
                    line: .saved(oldKey: "AKIA4EXAMPLEOLD")
                )
            )
        },
        ShotScene(
            id: "mac.settings.sync.s3-replace-key-empty",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3SheetPage(.fields(nil))
        },
        ShotScene(
            id: "mac.settings.sync.s3-replace-key-filled",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3SheetPage(.fields(nil), typed: typedKey)
                .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.sync.s3-replace-key-checking",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3SheetPage(.checking, typed: typedKey)
        },
        ShotScene(
            id: "mac.settings.sync.s3-replace-key-refused",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3SheetPage(.fields(.refused), typed: typedKey)
                .awaitingTypedText()
        },
        ShotScene(
            id: "mac.settings.sync.signed-out-s3-sign-in",
            size: CGSize(width: 690, height: 600),
            frame: .window(title: "Settings", titleBar: .hidden)
        ) {
            s3SheetPage(.fields(nil), shown: signedOutOfS3)
        },
    ]

    /// Waiting to sync while Dropbox asked bae to wait 42 more seconds, two
    /// hours after the last sync: what core shows for coven's cooling-down
    /// wait on a Dropbox library.
    private static let dropboxAskedToWait = BridgeSyncShown(
        status: BridgeMessage(
            key: "core.sync.status.waiting_to_sync",
            args: []
        ),
        shortStatus: BridgeMessage(
            key: "core.sync.status.waiting_to_sync",
            args: []
        ),
        tone: .warning,
        cause: .message(
            message: BridgeMessage(
                key: "core.sync.cause.provider_wait",
                args: [BridgeMessageArg(name: "provider", value: "Dropbox")]
            ),
            countdown: BridgeCountdown(
                key: "core.sync.cause.provider_wait.countdown",
                until: ShotClock.moment(secondsLeft: 42)
            )
        ),
        fix: nil,
        lastSynced: ShotClock.moment(secondsAgo: 2 * 3_600)
    )

    /// The new key the boards' sheets show typed.
    private static let typedKey = (
        accessKey: "AKIA4EXAMPLENEW", secretKey: "abcdefghijkl"
    )

    /// Signed out of S3, three days after the last sync.
    private static let signedOutOfS3 = BridgeSyncShown(
        status: BridgeMessage(key: "core.sync.status.signed_out_s3", args: []),
        shortStatus: BridgeMessage(
            key: "core.sync.status.signed_out",
            args: []
        ),
        tone: .warning,
        cause: .signedOut(provider: .s3),
        fix: .enterAccessKey,
        lastSynced: ShotClock.moment(secondsAgo: 3 * 86_400)
    )

    /// The S3 storage the boards draw.
    private static let boardS3Storage = BridgeStorageLocation.s3(
        bucket: "my-bucket",
        region: "us-east-1",
        endpoint: "https://s3.home.lan",
        profile: nil
    )

    /// The Sync page of the boards' S3 library, which records `key` for the
    /// person.
    @MainActor
    private static func s3Window(
        key: String,
        shown: BridgeSyncShown,
        keyReplacement: S3KeyReplacement
    ) -> some View {
        syncSettingsWindow(
            MacSettingsLibraryPreviewFixture(
                storage: boardS3Storage,
                storageAccess: .s3AccessKey(accessKeyId: key)
            ),
            shown: shown,
            keyReplacement: keyReplacement
        )
    }

    /// The page of the boards' S3 library, which records its old key, with
    /// the S3 key sheet open over it as `sheet` and `typed` show it. The
    /// page's own replacement stays closed: the scene attaches the sheet to
    /// the window, as `OverWindow.attachedSheet` does.
    @MainActor
    private static func s3SheetPage(
        _ sheet: S3KeyReplacement.Sheet,
        shown: BridgeSyncShown = .fixtureSynced,
        typed: (accessKey: String, secretKey: String) = ("", "")
    ) -> ShotStage {
        ShotStage(
            OverWindow.attachedSheet(
                MacSettingsSyncS3ReplaceKey(
                    replacement: S3KeyReplacement(sheet: sheet),
                    accessKey: typed.accessKey,
                    secretKey: typed.secretKey
                )
                .environment(PreviewData.previewSync()),
                over: s3Window(
                    key: "AKIA4EXAMPLEOLD",
                    shown: shown,
                    keyReplacement: S3KeyReplacement()
                )
            )
        )
        .awaitingSheet()
    }

    /// The page of the boards' S3 library, which records `key` for the
    /// person.
    @MainActor
    private static func s3Page(
        key: String,
        shown: BridgeSyncShown = .fixtureSynced,
        keyReplacement: S3KeyReplacement = S3KeyReplacement()
    ) -> ShotStage {
        ShotStage(
            s3Window(key: key, shown: shown, keyReplacement: keyReplacement)
        )
    }
}

/// The Settings window around the Sync page of `fixture`'s library: the
/// sidebar as `MacSettingsWindow` lists it, and the page `macSettingsSyncPreview`
/// builds beside it.
@MainActor
private func syncSettingsWindow(
    _ fixture: MacSettingsLibraryPreviewFixture,
    shown: BridgeSyncShown,
    undoneSetup: BridgeUndoneStorageSetup? = nil,
    restoreCode: RestoreCodeReveal.State = .masked(
        PreviewData.restoreCodeShare
    ),
    keyReplacement: S3KeyReplacement = S3KeyReplacement()
) -> some View {
    SettingsWindowShot(
        shown: shown,
        undoneSetup: undoneSetup,
        page: macSettingsSyncPreview(
            fixture,
            shown: shown,
            undoneSetup: undoneSetup,
            restoreCode: restoreCode,
            keyReplacement: keyReplacement
        )
    )
}

/// The Settings window on the Library pane, showing People and devices
/// `subpage` for an admin with `invites` open, with `alert` laid over it.
@MainActor
func peopleSettingsWindow(
    subpage: MacSettingsPeople.Subpage,
    invites: [BridgeInvite] = [],
    alert: (MacAlertWords, [MacAlertButton])
) -> some View {
    let membership = MembershipStore.stub(
        people:
            PreviewData.members(
                reaching: PreviewData.previewDropboxStorage
            )
            .ownRemovedDevicesLeftOut(),
        selfIsAdmin: true,
        invites: invites
    )
    return OverWindow.alert(
        alert,
        over: SettingsWindowShot(
            shown: .fixtureSynced,
            undoneSetup: nil,
            page: MacSettingsPeople(path: .constant([]), subpage: subpage)
                .environment(
                    PreviewData.previewSync()
                )
                .environment(
                    PreviewData.connectedConfigStore(
                        storage: PreviewData.previewDropboxStorage
                    )
                )
                .environment(membership)
        )
    )
}
