package fm.bae.app.fakecore

import uniffi.bae_bridge_shared.BridgeRowsOnScreen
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

/** The transfers area of a [FakeAppHandle], which delivers the download counts a test hands it. */
internal open class FakeTransfers(
    private val downloadCounts: FakeDownloadCountsSubscription = FakeDownloadCountsSubscription(),
    private val pinning: FakePinning? = null,
) : BridgeTransfers(TransfersNoHandle) {
    var phoneReleases: FakePhoneReleases? = null

    override fun close() {}

    private fun pins(): FakePinning = checkNotNull(pinning) { "the test reached a pin call, which its fake has no pin state for" }

    override fun subscribeListView(
        list: BridgeTransfersList,
        rows: BridgeRowsOnScreen,
    ): TransfersListViewSubscription =
        when (list) {
            is BridgeTransfersList.PhoneReleases -> (phoneReleases ?: unfaked("subscribeListView of PhoneReleases")).openView(list.filter)
            else -> downloadList(list).openView()
        }

    override fun subscribeListCount(list: BridgeTransfersList): TransfersListCountSubscription =
        when (list) {
            is BridgeTransfersList.PhoneReleases -> (phoneReleases ?: unfaked("subscribeListCount of PhoneReleases")).openCount(list.filter)
            else -> downloadList(list).openCount()
        }

    /** The queue's list, the one transfers list that the pin state answers. */
    private fun downloadList(list: BridgeTransfersList): FakeDownloadList {
        if (list != BridgeTransfersList.Downloads) unfaked("the transfers list $list")
        return checkNotNull(pinning) { "the test reached the download queue, which its fake has no pin state for" }.openList()
    }

    override fun subscribeDownloadCounts(): DownloadCountsSubscription = downloadCounts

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

    override suspend fun cancelDownload(releaseId: String) = pins().cancelDownload(releaseId)

    override suspend fun queuePinReleases(releaseIds: List<String>) = pins().queuePins(releaseIds)

    override suspend fun retryDownload(releaseId: String) = pins().retryDownload(releaseId)

    override suspend fun retryDownloads(): Unit = unfaked("retryDownloads")

    override suspend fun setDownloadsPaused(paused: Boolean) = pins().setPaused(paused)

    override suspend fun unpinReleases(releaseIds: List<String>) = pins().unpin(releaseIds)

    override suspend fun uploadReleases(releaseIds: List<String>): BridgeUploadReleasesOutcome = unfaked("uploadReleases")
}
