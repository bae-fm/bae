import BaeKit
import BaeKitStore
import Foundation

/// The reads of what sync is doing and what it waits on, for the status line
/// and the Activity panel, each a live read of its own.
@MainActor
final class SyncSubscriptions {
    private let appHandle: AppHandle
    private let syncStatusStore: SyncStatusStore
    private let syncActivityStore: SyncActivityStore
    private let unanswered: UnansweredCount?
    private var syncStatus: ScreenSubscription<SyncStatusSubscription>?
    private var syncIndicator: ScreenSubscription<SyncIndicatorSubscription>?
    private var syncing: ScreenSubscription<SyncingSubscription>?
    private var uploadingLine: ScreenSubscription<UploadingLineSubscription>?
    private var pinningLine: ScreenSubscription<PinningLineSubscription>?
    private var movingToThisDeviceLine:
        ScreenSubscription<MovingToThisDeviceLineSubscription>?
    private var metadataLine:
        ScreenSubscription<DownloadingMetadataLineSubscription>?

    init(
        appHandle: AppHandle,
        syncStatusStore: SyncStatusStore,
        syncActivityStore: SyncActivityStore,
        unanswered: UnansweredCount?
    ) {
        self.appHandle = appHandle
        self.syncStatusStore = syncStatusStore
        self.syncActivityStore = syncActivityStore
        self.unanswered = unanswered
    }

    func start() {
        syncStatus = ScreenSubscription(
            appHandle.sync().subscribeSyncStatus(),
            unanswered: unanswered,
            onValue: { [syncStatusStore] value in
                syncStatusStore.apply(value)
            },
            onError: { [syncStatusStore] error in syncStatusStore.fail(error) }
        )
        syncIndicator = ScreenSubscription(
            appHandle.sync().subscribeSyncIndicator(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(indicator: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .indicator)
            }
        )
        syncing = ScreenSubscription(
            appHandle.sync().subscribeSyncing(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(syncing: value.syncing)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .syncing)
            }
        )
        startTransferLines()
    }

    /// The reads of the lines that the panel lists under Transfers with a
    /// count and a bar.
    private func startTransferLines() {
        uploadingLine = ScreenSubscription(
            appHandle.sync().subscribeUploadingLine(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(uploads: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .uploads)
            }
        )
        pinningLine = ScreenSubscription(
            appHandle.sync().subscribePinningLine(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(pins: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .pins)
            }
        )
        movingToThisDeviceLine = ScreenSubscription(
            appHandle.sync().subscribeMovingToThisDeviceLine(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(movingToThisDevice: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .movingToThisDevice)
            }
        )
        metadataLine = ScreenSubscription(
            appHandle.sync().subscribeDownloadingMetadataLine(),
            unanswered: unanswered,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(metadata: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .metadata)
            }
        )
    }
}
