import BaeKit
import BaeKitStore
import Foundation

/// What the app does with each value the playback reads deliver.
struct PlaybackApplies {
    let values: @MainActor @Sendable (BridgePlaybackValues) -> Void
    let timeline: @MainActor @Sendable (BridgePlaybackTimeline) -> Void
    let queueStatus: @MainActor @Sendable (BridgeQueueStatus) -> Void
    let upNext: @MainActor @Sendable ([BridgeQueueEntry]) -> Void
    let preview: @MainActor @Sendable (BridgePreviewState) -> Void
    let mediaControl: @MainActor @Sendable (BridgeMediaControlPlayback) -> Void
}

@MainActor
final class CommonSubscriptions {
    private let appHandle: AppHandle
    private let configStore: ConfigStore
    private let syncStatusStore: SyncStatusStore
    private let syncActivityStore: SyncActivityStore
    private let outboxStore: OutboxStore
    private let downloadStore: DownloadStore
    private let playbackStore: PlaybackStore
    private let castStore: CastStore
    private let bugReporter: any BridgeBugReporter
    private let holding: HeldAnswers?
    private var playbackValues: ScreenSubscription<PlaybackValuesSubscription>?
    private var playbackTimeline:
        ScreenSubscription<PlaybackTimelineSubscription>?
    private var castReceivers: ScreenSubscription<CastReceiversSubscription>?
    private var castPickerListsNothing:
        ScreenSubscription<CastPickerListsNothingSubscription>?
    private var config: ScreenSubscription<ConfigSubscription>?
    private var queueStatus: ScreenSubscription<QueueStatusSubscription>?
    private var upNext: ScreenSubscription<UpNextSubscription>?
    private var preview: ScreenSubscription<PreviewSubscription>?
    private var mediaControl: ScreenSubscription<MediaControlSubscription>?
    private var saving: ScreenSubscription<SavingSubscription>?
    private var recordedStorage:
        ScreenSubscription<RecordedStorageSubscription>?
    private var uploadsPaused: ScreenSubscription<UploadsPausedSubscription>?
    private var downloadCounts: ScreenSubscription<DownloadCountsSubscription>?
    private var syncStatus: ScreenSubscription<SyncStatusSubscription>?
    private var syncIndicator: ScreenSubscription<SyncIndicatorSubscription>?
    private var syncing: ScreenSubscription<SyncingSubscription>?
    private var uploadingLine: ScreenSubscription<UploadingLineSubscription>?
    private var pinningLine: ScreenSubscription<PinningLineSubscription>?
    private var movingToThisDeviceLine:
        ScreenSubscription<MovingToThisDeviceLineSubscription>?
    /// The fast streams' feeds, which stop with these subscriptions.
    private var feeds: [LatestFeed] = []

    init(
        appHandle: AppHandle,
        configStore: ConfigStore,
        syncStatusStore: SyncStatusStore,
        syncActivityStore: SyncActivityStore,
        outboxStore: OutboxStore,
        downloadStore: DownloadStore,
        playbackStore: PlaybackStore,
        castStore: CastStore,
        bugReporter: any BridgeBugReporter,
        holding: HeldAnswers?
    ) {
        self.holding = holding
        self.appHandle = appHandle
        self.configStore = configStore
        self.syncStatusStore = syncStatusStore
        self.syncActivityStore = syncActivityStore
        self.outboxStore = outboxStore
        self.downloadStore = downloadStore
        self.playbackStore = playbackStore
        self.castStore = castStore
        self.bugReporter = bugReporter
    }

    func start(
        applying: PlaybackApplies,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        precondition(playbackValues == nil, "the subscriptions start once")
        playbackValues = ScreenSubscription(
            appHandle.playback().subscribePlaybackValues(),
            holding: holding,
            onValue: applying.values,
            onError: { [playbackStore] error in
                playbackStore.failValuesRead(error)
                onError(error)
            }
        )
        playbackTimeline = ScreenSubscription(
            appHandle.playback().subscribePlaybackTimeline(),
            holding: holding,
            onValue: applying.timeline,
            onError: onError
        )
        castReceivers = ScreenSubscription(
            appHandle.playback().subscribeCastReceivers(),
            holding: holding,
            onValue: { [castStore] receivers in
                castStore.receivers = receivers
            },
            onError: onError
        )
        castPickerListsNothing = ScreenSubscription(
            appHandle.playback().subscribeCastPickerListsNothing(),
            holding: holding,
            onValue: { [castStore] listsNothing in
                castStore.listsNothing = listsNothing
            },
            onError: onError
        )
        config = ScreenSubscription(
            appHandle.settings().subscribeConfig(),
            holding: holding,
            onValue: { [configStore] config in
                configStore.applyConfigSnapshot(config)
            },
            onError: onError
        )
        startQueueReads(applying: applying, onError: onError)
        startSettings(onError: onError)
        uploadsPaused = ScreenSubscription(
            appHandle.sync().subscribeUploadsPaused(),
            holding: holding,
            onValue: { [outboxStore] paused in
                outboxStore.applyUploadsPaused(paused)
            },
            onError: onError
        )
        downloadCounts = ScreenSubscription(
            appHandle.transfers().subscribeDownloadCounts(),
            holding: holding,
            onValue: { [downloadStore] counts in
                downloadStore.applyDownloadsPaused(counts.wait == .paused)
            },
            onError: onError
        )
        startFeeds(onError: onError)
        startSync()
    }

    /// The queue's status and Up Next, what the media controls show and the
    /// preview player's state, each a read of its own.
    private func startQueueReads(
        applying: PlaybackApplies,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        queueStatus = ScreenSubscription(
            appHandle.playback().subscribeQueueStatus(),
            holding: holding,
            onValue: applying.queueStatus,
            onError: { [playbackStore] error in
                playbackStore.failQueueStatusRead(error)
                onError(error)
            }
        )
        mediaControl = ScreenSubscription(
            appHandle.playback().subscribeMediaControl(),
            holding: holding,
            onValue: applying.mediaControl,
            onError: onError
        )
        upNext = ScreenSubscription(
            appHandle.playback().subscribeUpNext(),
            holding: holding,
            onValue: applying.upNext,
            onError: onError
        )
        #if os(macOS)
            // Only the macOS app audition-plays files, so only it reads what
            // the preview player holds.
            preview = ScreenSubscription(
                appHandle.playback().subscribePreview(),
                holding: holding,
                onValue: applying.preview,
                onError: onError
            )
        #endif
    }

    /// The settings' other concerns, each a live read of its own: how this
    /// device saves, and the recorded storage.
    private func startSettings(
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        saving = ScreenSubscription(
            appHandle.settings().subscribeSaving(),
            holding: holding,
            onValue: { [configStore] saving in
                configStore.applySavingSnapshot(saving)
            },
            onError: onError
        )
        recordedStorage = ScreenSubscription(
            appHandle.settings().subscribeRecordedStorage(),
            holding: holding,
            onValue: { [configStore] recorded in
                configStore.applyRecordedStorageSnapshot(recorded)
            },
            onError: onError
        )
    }

    /// The fast streams core writes, telling `onError` each failed read of
    /// the ones that have failed reads.
    private func startFeeds(
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        feeds =
            outboxStore.feedTransfers(from: appHandle, onError: onError) + [
                syncActivityStore.feedBars(from: appHandle),
                downloadStore.releaseProgress.feed(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
                playbackStore.trackBuffered.feed(
                    from: appHandle,
                    bugReporter: bugReporter
                ),
            ]
    }

    /// What sync is doing and what it waits on, for the status line and the
    /// Activity panel.
    private func startSync() {
        syncStatus = ScreenSubscription(
            appHandle.sync().subscribeSyncStatus(),
            holding: holding,
            onValue: { [syncStatusStore] value in
                syncStatusStore.apply(value)
            },
            onError: { [syncStatusStore] error in syncStatusStore.fail(error) }
        )
        syncIndicator = ScreenSubscription(
            appHandle.sync().subscribeSyncIndicator(),
            holding: holding,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(indicator: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .indicator)
            }
        )
        syncing = ScreenSubscription(
            appHandle.sync().subscribeSyncing(),
            holding: holding,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(syncing: value.syncing)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .syncing)
            }
        )
        uploadingLine = ScreenSubscription(
            appHandle.sync().subscribeUploadingLine(),
            holding: holding,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(uploads: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .uploads)
            }
        )
        pinningLine = ScreenSubscription(
            appHandle.sync().subscribePinningLine(),
            holding: holding,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(pins: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .pins)
            }
        )
        movingToThisDeviceLine = ScreenSubscription(
            appHandle.sync().subscribeMovingToThisDeviceLine(),
            holding: holding,
            onValue: { [syncActivityStore] value in
                syncActivityStore.apply(movingToThisDevice: value)
            },
            onError: { [syncActivityStore] error in
                syncActivityStore.fail(error, in: .movingToThisDevice)
            }
        )
    }

}
