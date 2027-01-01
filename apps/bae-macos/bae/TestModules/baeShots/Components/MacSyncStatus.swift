import BaeKit
import BaeKitServices
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import SettingsWindow
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSyncStatus` for storage that refuses this Mac's S3 key, and for
    /// Dropbox asking bae to wait. The
    /// preview's remedy line, what bae does next, has no line in the view:
    /// the cause is the one line core gives.
    public static let macSyncStatusScenes: [ShotScene] = [
        syncStatus("mac.component.sync-status.status", height: 100),
        syncStatus(
            "mac.component.sync-status.no-tone",
            height: 100,
            tone: .neutral
        ),
        syncStatus(
            "mac.component.sync-status.cause",
            height: 150,
            cause: .signedOut(provider: .s3)
        ),
        syncStatus(
            "mac.component.sync-status.countdown",
            height: 170,
            waiting: true,
            cause: .message(
                message: BridgeMessage(
                    key: "core.sync.cause.provider_wait",
                    args: [BridgeMessageArg(name: "provider", value: "Dropbox")]
                ),
                countdown: BridgeCountdown(
                    key: "core.sync.cause.provider_wait.countdown",
                    until: ShotClock.moment(secondsLeft: 42)
                )
            )
        ),
        syncStatus(
            "mac.component.sync-status.tone-success",
            height: 100,
            tone: .success
        ),
        syncStatus(
            "mac.component.sync-status.fix",
            height: 150,
            fix: .enterAccessKey
        ),
        syncStatus(
            "mac.component.sync-status.last-synced",
            height: 140,
            lastSynced: ShotClock.moment(secondsAgo: 3 * 86_400)
        ),
    ]

    private static func syncStatus(
        _ id: String,
        height: CGFloat,
        waiting: Bool = false,
        tone: BridgeSyncTone = .warning,
        cause: BridgeSyncCause? = nil,
        fix: BridgeSyncFix? = nil,
        lastSynced: Date? = nil
    ) -> ShotScene {
        component(id, width: 484, height: height) {
            ShotBox {
                MacSyncStatus(
                    actions: SyncFixActions(
                        onResetDevice: { _, _ in },
                        onRestoreFromCode: { _ in },
                        onCheckForUpdates: {},
                        onRemoveLibrary: {},
                        onEnterAccessKey: {}
                    )
                )
            }
            .environment(
                SyncStatusStore(
                    snapshot: BridgeSyncStatusSnapshot(
                        shown: BridgeSyncShown(
                            status: BridgeMessage(
                                key: waiting
                                    ? "core.sync.status.waiting_to_sync"
                                    : "core.sync.status.signed_out_s3",
                                args: []
                            ),
                            shortStatus: BridgeMessage(
                                key: waiting
                                    ? "core.sync.status.waiting_to_sync"
                                    : "core.sync.status.signed_out",
                                args: []
                            ),
                            tone: tone,
                            cause: cause,
                            fix: fix,
                            lastSynced: lastSynced
                        ),
                        setupRunning: false,
                        cloudHome: .recorded(
                            location: PreviewData.previewDropboxStorage
                        ),
                        undoneSetup: nil
                    )
                )
            )
            .environment(Sync.stub())
            #if BAE_OAUTH_PROVIDERS
                .environment(CloudSyncSetup())
            #endif
        }
    }
}
