import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosSync
@testable import ShotsHarness

extension ShotScene {
    /// The Sync page (`ios.settings.sync.`): on S3, Dropbox and OneDrive,
    /// with the code shown, waiting with its countdown, signed out of Dropbox
    /// and of S3, and the S3 key sheet open empty, filled, refused and
    /// checking, and after the key was replaced; and of a library that Ana's
    /// Mac keeps, connected on the local network, with no answer, and with the
    /// local network off.
    static let syncScenes: [ShotScene] = [
        ShotScene(id: "ios.settings.sync.s3") {
            syncPage(BoardSync.s3)
        },
        ShotScene(id: "ios.settings.sync.dropbox") {
            syncPage(BoardSync.dropbox)
        },
        ShotScene(id: "ios.settings.sync.onedrive") {
            syncPage(BoardSync.oneDrive)
        },
        ShotScene(id: "ios.settings.sync.code-shown", touches: "Show code") {
            syncPage(BoardSync.dropbox)
        },
        ShotScene(id: "ios.settings.sync.pending") {
            syncPage(
                BoardSync.dropbox,
                shown: shown(
                    key: "core.sync.status.waiting_to_sync",
                    cause: .message(
                        message: BridgeMessage(
                            key: "core.sync.cause.provider_wait",
                            args: [BridgeMessageArg(name: "provider", value: "Dropbox")]
                        ),
                        countdown: BridgeCountdown(
                            key: "core.sync.cause.provider_wait.countdown",
                            until: BaeShotLook.clock.addingTimeInterval(42)
                        )
                    ),
                    lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 3_600)
                )
            )
        },
        ShotScene(id: "ios.settings.sync.new-restore-code") {
            syncPage(
                BoardSync.dropbox,
                shown: shown(
                    key: "core.sync.status.new_restore_code",
                    cause: .enterNewRestoreCode(
                        madeOn: BridgeMessage(
                            key: "core.sync.cause.new_code_made_on",
                            args: [BridgeMessageArg(name: "device", value: "Mac")]
                        )
                    ),
                    fix: .enterRestoreCode(warning: .restoreFromCloudWarning),
                    lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 3_600)
                )
            )
        },
        ShotScene(id: "ios.settings.sync.signed-out-dropbox") {
            syncPage(
                BoardSync.dropbox,
                shown: shown(
                    key: "core.sync.status.signed_out_dropbox",
                    cause: .signedOut(provider: .dropbox),
                    fix: .signIn(provider: .dropbox),
                    lastSynced: threeDaysAgo
                )
            )
        },
        ShotScene(id: "ios.settings.sync.signed-out-s3") {
            syncPage(BoardSync.s3, shown: signedOutOfS3)
        },
        ShotScene(id: "ios.settings.sync.signed-out-s3-sign-in") {
            syncPage(BoardSync.s3, shown: signedOutOfS3, sheet: .fields(nil))
        },
        ShotScene(id: "ios.settings.sync.s3-replace-key-empty") {
            syncPage(BoardSync.s3, sheet: .fields(nil))
        },
        ShotScene(id: "ios.settings.sync.s3-replace-key-filled") {
            syncPage(BoardSync.s3, sheet: .fields(nil), typed: newKey)
        },
        ShotScene(id: "ios.settings.sync.s3-replace-key-refused") {
            syncPage(BoardSync.s3, sheet: .fields(.refused), typed: newKey)
        },
        ShotScene(id: "ios.settings.sync.s3-replace-key-checking") {
            syncPage(BoardSync.s3, sheet: .checking, typed: newKey)
        },
        ShotScene(id: "ios.settings.sync.s3-key-replaced") {
            syncPage(
                BoardSync.s3,
                keyId: BoardSync.newKey,
                line: .saved(oldKey: BoardSync.oldKey)
            )
        },
        ShotScene(id: "ios.settings.sync.kept-on") {
            syncPage(BoardSync.keptOn, route: .localNetwork)
        },
        ShotScene(id: "ios.settings.sync.kept-on-no-answer") {
            syncPage(BoardSync.keptOn, shown: BoardSync.noAnswer)
        },
        ShotScene(id: "ios.settings.sync.kept-on-local-network-off") {
            syncPage(
                BoardSync.keptOn,
                shown: shown(
                    key: "core.sync.status.local_network_off",
                    cause: .localNetworkOff(computer: BoardSync.computer),
                    fix: .turnOnLocalNetwork,
                    lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 3_600)
                )
            )
        },
    ]

    /// The Sync page of a library kept in `location`, whose status is
    /// `shown`, connected by `route` when a computer keeps it, with the S3 key sheet showing `sheet` and its fields holding
    /// `typed`, or the page showing `line` after a key was replaced. The
    /// scene waits for the restore code, and for the caret when the sheet
    /// shows its fields.
    private static func syncPage(
        _ location: BridgeStorageLocation,
        shown: BridgeSyncShown = .fixtureSynced,
        route: BridgeComputerRoute? = nil,
        keyId: String = BoardSync.oldKey,
        sheet: S3KeyReplacement.Sheet? = nil,
        line: S3KeyReplacement.Line? = nil,
        typed: S3KeyReplacementSheet.Typed = S3KeyReplacementSheet.Typed()
    ) -> ShotStage {
        let library = ShotLibrary()
        var access: BridgeMemberAccess?
        if case .s3 = location {
            access = .s3AccessKey(accessKeyId: keyId)
        }
        library.configStore.applyRecordedStorageSnapshot(
            BridgeRecordedStorage(location: location, access: access)
        )
        library.syncStatus.apply(
            BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                cloudHome: BoardSync.cloudHome(of: location, route: route),
                undoneSetup: nil
            )
        )
        library.sync = Sync(generateRestoreCode: library.awaited { BoardSync.restoreCode })
        let caret: Bool =
            if case .fields = sheet { true }
            else { false }
        return library.stage(
            IosSettingsSync(
                back: Text("Library"),
                keyReplacement: S3KeyReplacement(sheet: sheet, line: line),
                typed: typed
            )
            // The page makes the restore code as it shows, and has Show code
            // only once it has the code, which is later than the answer. Its
            // command counts in the scene's answers until then.
            .environment(\.commandCount, library.answers),
            isDrawn: { caret ? $0.windowHoldsFocus : true }
        )
    }

    /// A status worded by core's `key`, in the warning tone, with its cause,
    /// fix and when it last synced.
    private static func shown(
        key: String,
        cause: BridgeSyncCause? = nil,
        fix: BridgeSyncFix? = nil,
        lastSynced: Date? = nil
    ) -> BridgeSyncShown {
        BridgeSyncShown(
            status: BridgeMessage(key: key, args: []),
            shortStatus: BridgeMessage(key: key, args: []),
            tone: .warning,
            cause: cause,
            fix: fix,
            lastSynced: lastSynced
        )
    }

    private static var signedOutOfS3: BridgeSyncShown {
        shown(
            key: "core.sync.status.signed_out_s3",
            cause: .signedOut(provider: .s3),
            fix: .enterAccessKey,
            lastSynced: threeDaysAgo
        )
    }

    private static var threeDaysAgo: Date {
        BaeShotLook.clock.addingTimeInterval(-3 * 86_400)
    }

    /// The new key the boards' sheet holds.
    private static var newKey: S3KeyReplacementSheet.Typed {
        S3KeyReplacementSheet.Typed(keyId: BoardSync.newKey, secret: "abcdefghijkl")
    }
}
