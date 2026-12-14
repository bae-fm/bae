package fm.bae.app.playback

import uniffi.bae_bridge_transfers.BridgeMoveToThisDeviceFeeds
import uniffi.bae_bridge_transfers.BridgeOutboxFeeds
import uniffi.bae_bridge_transfers.BridgeStorageFilter
import uniffi.bae_bridge_transfers.BridgeStorageSort
import uniffi.bae_bridge_transfers.BridgeTransfers
import uniffi.bae_bridge_transfers.BridgeTransfersList
import uniffi.bae_bridge_transfers.BridgeUploadReleasesOutcome
import uniffi.bae_bridge_transfers.DownloadCountsSubscription
import uniffi.bae_bridge_transfers.StorageDownloadQueueSubscription
import uniffi.bae_bridge_transfers.StorageOutputQueueSubscription
import uniffi.bae_bridge_transfers.StorageSelectionSubscription
import uniffi.bae_bridge_transfers.StorageUploadQueueSubscription
import uniffi.bae_bridge_transfers.TransfersFastValueStream
import uniffi.bae_bridge_transfers.TransfersListCountSubscription
import uniffi.bae_bridge_transfers.TransfersListViewSubscription
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

/** The transfers area of a [FakeAppHandle], which delivers what a test hands its two subscriptions. */
internal open class FakeTransfers(
    private val downloadCounts: FakeDownloadCountsSubscription = FakeDownloadCountsSubscription(),
    private val unmeteredOnly: FakeUnmeteredOnlySubscription = FakeUnmeteredOnlySubscription(),
) : BridgeTransfers(TransfersNoHandle) {
    override fun close() {}

    override fun subscribeListView(
        list: BridgeTransfersList,
        first: ULong,
        last: ULong,
    ): TransfersListViewSubscription = unfaked("subscribeListView")

    override fun subscribeListCount(list: BridgeTransfersList): TransfersListCountSubscription = unfaked("subscribeListCount")

    override fun subscribeDownloadCounts(): DownloadCountsSubscription = downloadCounts

    override fun subscribeUnmeteredOnly() = unmeteredOnly

    override fun subscribeUploadsPaused() = FakeUploadsPausedSubscription()

    override fun feedDownloadTransfers(): TransfersFastValueStream = FakeTransfersFastValueStream()

    override fun feedMoveToThisDeviceTransfers(): BridgeMoveToThisDeviceFeeds =
        BridgeMoveToThisDeviceFeeds.Streams(FakeTransfersFastValueStream(), FakeTransfersFastValueStream())

    override fun feedOutboxTransfers(): BridgeOutboxFeeds =
        BridgeOutboxFeeds.Streams(FakeTransfersFastValueStream(), FakeTransfersFastValueStream())

    override fun feedUploadFileShares(): TransfersFastValueStream = FakeTransfersFastValueStream()

    override fun feedPinFileShares(): TransfersFastValueStream = FakeTransfersFastValueStream()

    override fun subscribeStorageSelection(
        filter: BridgeStorageFilter,
        search: String,
    ): StorageSelectionSubscription = unfaked("subscribeStorageSelection")

    override suspend fun storageIdsBetween(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        from: String,
        to: String,
    ): List<String> = unfaked("storageIdsBetween")

    override suspend fun storageIds(
        filter: BridgeStorageFilter,
        search: String,
    ): List<String> = unfaked("storageIds")

    override fun subscribeStorageUploadQueue(): StorageUploadQueueSubscription = unfaked("subscribeStorageUploadQueue")

    override fun subscribeStorageDownloadQueue(): StorageDownloadQueueSubscription = unfaked("subscribeStorageDownloadQueue")

    override fun subscribeStorageOutputQueue(): StorageOutputQueueSubscription = unfaked("subscribeStorageOutputQueue")

    override suspend fun cancelDownload(releaseId: String): Unit = unfaked("cancelDownload")

    override suspend fun queuePinReleases(releaseIds: List<String>): Unit = unfaked("queuePinReleases")

    override suspend fun retryDownload(releaseId: String): Unit = unfaked("retryDownload")

    override suspend fun retryDownloads(): Unit = unfaked("retryDownloads")

    override suspend fun setDownloadsPaused(paused: Boolean): Unit = unfaked("setDownloadsPaused")

    override suspend fun unpinReleases(releaseIds: List<String>): Unit = unfaked("unpinReleases")

    override suspend fun uploadReleases(releaseIds: List<String>): BridgeUploadReleasesOutcome = unfaked("uploadReleases")

    override suspend fun cancelReleaseTransition(releaseId: String): Unit = unfaked("cancelReleaseTransition")

    override suspend fun getUploadsPaused(): Boolean = unfaked("getUploadsPaused")

    override suspend fun retryOutbox(): Unit = unfaked("retryOutbox")

    override suspend fun setUnmeteredOnly(unmeteredOnly: Boolean): Unit = unfaked("setUnmeteredOnly")

    override suspend fun setSyncPaused(paused: Boolean): Unit = unfaked("setSyncPaused")
}
