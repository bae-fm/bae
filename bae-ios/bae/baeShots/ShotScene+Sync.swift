import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// The Sync page (`ios.settings.sync.`): on S3, Dropbox and OneDrive,
    /// with the code shown, waiting with its countdown, signed out of Dropbox
    /// and of S3, and the S3 key sheet open empty, filled, refused and
    /// checking, and after the key was replaced.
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
        ShotScene(id: "ios.settings.sync.code-shown", taps: "Show code") {
            syncPage(BoardSync.dropbox)
        },
        ShotScene(id: "ios.settings.sync.pending") {
            syncPage(
                BoardSync.dropbox,
                shown: shown(
                    .waitingToSync,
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
        ShotScene(id: "ios.settings.sync.every-state", frame: .component) {
            ShotStage(newRestoreCodeStatus)
        },
        ShotScene(id: "ios.settings.sync.signed-out-dropbox") {
            syncPage(
                BoardSync.dropbox,
                shown: shown(
                    .signedOutOfDropbox,
                    key: "core.sync.status.signed_out_dropbox",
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
    ]

    /// The Sync page of a library kept in `location`, whose status is
    /// `shown`, with the S3 key sheet showing `sheet` and its fields holding
    /// `typed`, or the page showing `line` after a key was replaced. The
    /// scene waits for the restore code, and for the caret when the sheet
    /// shows its fields.
    private static func syncPage(
        _ location: BridgeStorageLocation,
        shown: BridgeSyncShown = .fixtureSynced,
        keyId: String = BoardSync.oldKey,
        sheet: S3KeyReplacement.Sheet? = nil,
        line: S3KeyReplacement.Line? = nil,
        typed: S3KeyReplacementSheet.Typed = S3KeyReplacementSheet.Typed()
    ) -> ShotStage {
        let library = ShotLibrary()
        var config = BoardConfig.homeMusic
        config.storage = location
        if case .s3 = location {
            config.storageAccess = .s3AccessKey(accessKeyId: keyId)
        }
        library.configStore.applyConfigSnapshot(config)
        library.syncStatus.apply(
            BridgeSyncStatusSnapshot(
                shown: shown,
                setupRunning: false,
                hasCloudHome: true,
                undoneSetup: nil
            )
        )
        library.sync = Sync(generateRestoreCode: library.awaited { BoardSync.restoreCode })
        let caret: Bool =
            if case .fields = sheet { true }
            else { false }
        return library.stage(
            SyncScreen(
                back: Text("Library"),
                keyReplacement: S3KeyReplacement(sheet: sheet, line: line),
                typed: typed
            ),
            isDrawn: { caret ? $0.windowHoldsFocus : true }
        )
    }

    /// A status of `status`, worded by core's `key`, in the warning tone,
    /// with its cause, fix and when it last synced.
    private static func shown(
        _ status: BridgeSyncStatusWord,
        key: String,
        cause: BridgeSyncCause? = nil,
        fix: BridgeSyncFix? = nil,
        lastSynced: Date? = nil
    ) -> BridgeSyncShown {
        BridgeSyncShown(
            status: status,
            statusKey: key,
            shortStatusKey: key,
            tone: .warning,
            cause: cause,
            fix: fix,
            lastSynced: lastSynced
        )
    }

    /// The Sync page's status after another device made a new restore code:
    /// the words, cause, fix and last sync the board shows, as the page words
    /// them.
    private static var newRestoreCodeStatus: some View {
        let shown = shown(
            .newRestoreCode,
            key: "core.sync.status.new_restore_code",
            cause: .enterNewRestoreCode(
                madeOn: BridgeMessage(
                    key: "core.sync.cause.new_code_made_on",
                    args: [BridgeMessageArg(name: "device", value: "Mac")]
                )
            ),
            fix: .enterRestoreCode,
            lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 3_600)
        )
        return IosSyncStatus(
            Text(verbatim: shown.statusLine),
            tone: shown.statusTone,
            cause: shown.iosCauseLine.map { Text(verbatim: $0) },
            fix: IosSyncFix(
                label: Text(verbatim: localizedCoreString("core.sync.enter_restore_code")),
                action: {}
            ),
            lastSynced: shown.lastSyncedLine(now: BaeShotLook.clock).map { Text(verbatim: $0) }
        )
    }

    private static var signedOutOfS3: BridgeSyncShown {
        shown(
            .signedOutOfS3,
            key: "core.sync.status.signed_out_s3",
            cause: .changesStayOnDevice,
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
