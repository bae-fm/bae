import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// What the reads that `CommonSubscriptions` starts for the Mac's
/// `AppService` hand each store, over a faked `AppHandle`.
@MainActor
@Suite("Common subscriptions", .serialized)
struct CommonSubscriptionsTests {
    @Test(
        "each pulled sync status reaches its store, and a failed read shows as unreadable until the next value"
    )
    func pulledSyncStatusReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncStatusStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.shown == nil && !store.unreadable)

        let synced = BridgeSyncStatusSnapshot(
            shown: .fixtureSynced,
            setupRunning: false,
            cloudHome: .recorded(location: .fakeS3),
            undoneSetup: nil
        )
        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.status.key == "core.sync.synced" }

        handle.failSyncStatusRead(
            .Diagnostic(category: .database, detail: "the read failed")
        )
        try await Wait.until { store.unreadable }

        handle.deliverSyncStatus(synced)
        try await Wait.until { store.shown?.status.key == "core.sync.synced" }
    }

    @Test("each pulled indicator reaches its store")
    func pulledIndicatorReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.indicator == nil)

        handle.deliverSyncIndicator(indicator(ring: .turns))
        try await Wait.until { store.indicator?.ring == .turns }

        handle.deliverSyncIndicator(indicator(ring: nil))
        try await Wait.until {
            store.indicator != nil && store.indicator?.ring == nil
        }
    }

    @Test("each pulled Uploading line reaches its store, and none clears it")
    func pulledUploadingLineReachesTheStore() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()
        #expect(store.uploads == nil)

        handle.deliverUploadingLine(
            BridgeUploadQueueActivity(
                batch: BridgeTransferBatch(done: 0, total: 2),
                wait: nil,
                paused: false
            )
        )
        try await Wait.until { store.uploads?.batch.total == 2 }

        handle.deliverUploadingLine(nil)
        try await Wait.until { store.uploads == nil }
    }

    @Test(
        "a failed read of one Activity line shows until that line is read again"
    )
    func aFailedLineReadShowsUntilThatLineIsReadAgain() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()

        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "the read failed"
        )
        handle.fakeSync.uploadingLine.values.fail(failure)
        try await Wait.until { store.error != nil }
        #expect(store.error == DisplayError(failure))

        // Another line's read leaves the failure.
        handle.fakeSync.pinningLine.values.deliver(
            BridgeDownloadQueueActivity(
                batch: BridgeTransferBatch(done: 0, total: 1),
                wait: nil,
                paused: false
            )
        )
        try await Wait.until { store.pins != nil }
        #expect(store.error == DisplayError(failure))

        handle.deliverUploadingLine(nil)
        try await Wait.until { store.error == nil }
    }

    @Test("the uploading line and its bar arrive on their own")
    func uploadingLineAndBarDeliverIndependently() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        let store = appService.syncActivityStoreForTesting
        appService.startCommonSubscriptions()

        let shares = CallLog<Double?>()
        let following = ValueFollowing<Double> { share, _ in
            shares.record(share)
        }
        following.follow(store.bar(.uploads))
        defer { following.stop() }
        let published = CallLog<String>()
        func observeLines() {
            withObservationTracking {
                _ = store.uploads
            } onChange: {
                published.record("uploading")
            }
            withObservationTracking {
                _ = store.pins
            } onChange: {
                published.record("pinning")
            }
            withObservationTracking {
                _ = store.movingToThisDevice
            } onChange: {
                published.record("moving")
            }
        }

        observeLines()
        handle.deliverUploadingLine(
            BridgeUploadQueueActivity(
                batch: BridgeTransferBatch(done: 1, total: 2),
                wait: nil,
                paused: false
            )
        )
        try await Wait.until { store.uploads != nil }
        #expect(published.all == ["uploading"])
        #expect(shares.all == [nil])

        observeLines()
        try #require(handle.fakeSync.activityBars.value)
            .deliver([
                BridgeFastValueChange(
                    key: BridgeActivityLine.uploads.streamKey(),
                    value: .activityBar(bar: .share(fraction: 0.5))
                )
            ])
        try await Wait.until { shares.all == [nil, 0.5] }
        #expect(published.all == ["uploading"])
    }

    @Test(
        "a failed read of the settings is told to the app, and the last settings stay"
    )
    func aFailedSettingsReadIsHeardAndKeepsTheLastValue() async throws {
        let handle = FakeAppHandle()
        let uiStore = UiStore()
        let appService = makeAppService(handle: handle, uiStore: uiStore)
        appService.startCommonSubscriptions()
        handle.fakeSettings.config.values.deliver(.fake(libraryId: "first"))
        try await Wait.until { appService.libraryId == "first" }

        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "the read failed"
        )
        handle.fakeSettings.config.values.fail(failure)
        try await Wait.until { uiStore.lastError != nil }
        #expect(uiStore.lastError == DisplayError(failure))
        #expect(appService.libraryId == "first")
    }

    @Test(
        "the pause of the uploads and the pause of the downloads each reach their own store"
    )
    func theUploadPauseAndDownloadPauseReachTheirStores() async throws {
        let handle = FakeAppHandle()
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()
        func counts(_ wait: BridgeQueueWait) -> BridgeDownloadCounts {
            BridgeDownloadCounts(
                total: BridgeDownloadProgress(
                    queued: 1,
                    active: 0,
                    waiting: 0,
                    failed: 0
                ),
                hasEntries: true,
                hasFailures: false,
                wait: wait,
                paused: wait == .paused
            )
        }

        handle.deliverUploadsPaused(true)
        handle.fakeTransfers.deliverDownloadCounts(counts(.paused))
        try await Wait.until {
            appService.uploadsPausedForTesting
                && appService.downloadsPausedForTesting == true
        }

        handle.deliverUploadsPaused(false)
        handle.fakeTransfers.deliverDownloadCounts(counts(.offline))
        try await Wait.until {
            !appService.uploadsPausedForTesting
                && appService.downloadsPausedForTesting == false
        }
    }

    private func indicator(ring: BridgeActivityRing?) -> BridgeSyncIndicator {
        BridgeSyncIndicator(
            ring: ring,
            held: false,
            metadataWaiting: false,
            failure: nil,
            fullDisk: nil
        )
    }
}
