package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_albums.BridgeReleaseDownloadStatus
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeReleaseStorageState
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeReleaseStorageAction
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeTransferBatch
import uniffi.bae_bridge_transfers.BridgeDownloadCounts
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgeDownloadState
import uniffi.bae_bridge_transfers.BridgeTransfersListCount
import uniffi.bae_bridge_transfers.BridgeTransfersListCountExtra
import uniffi.bae_bridge_transfers.BridgeTransfersListRows
import uniffi.bae_bridge_transfers.BridgeTransfersListView
import uniffi.bae_bridge_transfers.TransfersListCountSubscription
import uniffi.bae_bridge_transfers.TransfersListViewSubscription
import uniffi.bae_bridge_transfers.NoHandle as TransfersNoHandle

/** A pin call the app made to the fake core, with its arguments, in the order the calls reached it. */
internal sealed interface PinCall {
    data class QueuePins(
        val releaseIds: List<String>,
    ) : PinCall

    data class CancelDownload(
        val releaseId: String,
    ) : PinCall

    data class RetryDownload(
        val releaseId: String,
    ) : PinCall

    data object RetryDownloads : PinCall

    data class SetDownloadsPaused(
        val paused: Boolean,
    ) : PinCall

    data class UnpinReleases(
        val releaseIds: List<String>,
    ) : PinCall
}

/**
 * What a fake core answers about pinning: which releases the test offers to pin, which of them are pinned, and the
 * download queue, with the answers each of those reads owes (the release's storage, the queue's counts and rows, the
 * Activity sheet's Pinning line and the sync indicator).
 *
 * A call the app makes changes that state as core's would, and the reads then owe the new values: a pin queued while
 * the queue is not paused runs at once, which pins the release, or fails it with [failure] when a test sets one; a
 * pin queued while the queue is paused waits. A read owes a value only when it differs from the one it last owed, as
 * core's live queries do. Every call is recorded in [calls].
 */
internal class FakePinning(
    private val downloadCounts: FakeDownloadCountsSubscription,
    private val syncIndicator: FakeSyncIndicatorSubscription,
    private val pinningLine: FakePinningLineSubscription,
) {
    private class Entry(
        val releaseId: String,
        var state: BridgeDownloadState,
    )

    private val lock = Any()
    private val titles = mutableMapOf<String, String>()
    private val pinned = mutableMapOf<String, Boolean>()
    private val queue = mutableListOf<Entry>()
    private val storageReads = mutableListOf<FakeReleaseStorageBandSubscription>()
    private val lists = mutableListOf<FakeDownloadList>()

    private var lastCounts: BridgeDownloadCounts = BridgeFixtures.downloadCounts()
    private var lastIndicator = BridgeSyncIndicator(moving = false, held = false, failure = null)
    private var lastPinningLine: BridgeDownloadQueueActivity? = null

    /** Whether the queue is paused. */
    var paused = false
        private set

    /** Why a pin that runs fails, or null while pins that run succeed. */
    @Volatile
    var failure: String? = null

    private val recorded = mutableListOf<PinCall>()

    /** The pin calls the app has made, in the order they reached the fake. */
    val calls: List<PinCall> get() = synchronized(lock) { recorded.toList() }

    /** The release [releaseId], titled [title], is one the library offers to pin; [isPinned] says whether it is. */
    fun offer(
        releaseId: String,
        title: String,
        isPinned: Boolean = false,
    ) {
        synchronized(lock) {
            titles[releaseId] = title
            pinned[releaseId] = isPinned
        }
    }

    /** Put [releaseId]'s pin in the queue without a call, to set the state a test starts from. */
    fun queued(releaseId: String) {
        synchronized(lock) {
            check(releaseId in titles) { "$releaseId is not offered to pin" }
            queue += Entry(releaseId, BridgeDownloadState.Queued)
        }
    }

    /** Pause or resume the queue without a call, as the person's pause on another screen or device does. */
    fun pause(paused: Boolean) {
        synchronized(lock) {
            this.paused = paused
            run()
        }
        changed()
    }

    // What the app's calls do.

    fun queuePins(releaseIds: List<String>) =
        change(PinCall.QueuePins(releaseIds)) {
            releaseIds.forEach { id -> if (queue.none { it.releaseId == id }) queue += Entry(id, BridgeDownloadState.Queued) }
            run()
        }

    fun cancelDownload(releaseId: String) = change(PinCall.CancelDownload(releaseId)) { queue.removeAll { it.releaseId == releaseId } }

    fun retryDownload(releaseId: String) =
        change(PinCall.RetryDownload(releaseId)) {
            queue.filter { it.releaseId == releaseId && it.state is BridgeDownloadState.Failed }.forEach {
                it.state =
                    BridgeDownloadState.Queued
            }
            run()
        }

    fun retryDownloads() =
        change(PinCall.RetryDownloads) {
            queue.filter { it.state is BridgeDownloadState.Failed }.forEach { it.state = BridgeDownloadState.Queued }
            run()
        }

    fun setPaused(paused: Boolean) =
        change(PinCall.SetDownloadsPaused(paused)) {
            this.paused = paused
            run()
        }

    fun unpin(releaseIds: List<String>) = change(PinCall.UnpinReleases(releaseIds)) { releaseIds.forEach { pinned[it] = false } }

    /** The queued pins run, unless the queue is paused: each is pinned, or fails with [failure]. */
    private fun run() {
        if (paused) return
        val why = failure
        queue.filter { it.state == BridgeDownloadState.Queued }.forEach { entry ->
            if (why == null) {
                queue -= entry
                pinned[entry.releaseId] = true
            } else {
                entry.state = BridgeDownloadState.Failed(why)
            }
        }
    }

    private fun change(
        call: PinCall,
        update: () -> Unit,
    ) {
        synchronized(lock) {
            recorded += call
            update()
        }
        changed()
    }

    // What the reads answer.

    /** The storage of [releaseId] as the album page reads it, or null for a release no test offers to pin. */
    fun storageBand(releaseId: String): BridgeReleaseStorageBand? =
        synchronized(lock) {
            if (releaseId !in titles) return null
            val entry = queue.firstOrNull { it.releaseId == releaseId }
            val isPinned = pinned.getValue(releaseId)
            val status =
                when (val state = entry?.state) {
                    null -> if (isPinned) BridgeReleaseDownloadStatus.Downloaded else BridgeReleaseDownloadStatus.Available
                    BridgeDownloadState.Queued -> BridgeReleaseDownloadStatus.Queued
                    BridgeDownloadState.Active -> BridgeReleaseDownloadStatus.Downloading
                    is BridgeDownloadState.Failed -> BridgeReleaseDownloadStatus.Failed(state.error)
                }
            val actions =
                when {
                    entry != null -> emptyList()
                    isPinned -> listOf(BridgeReleaseStorageAction.UNPIN)
                    else -> listOf(BridgeReleaseStorageAction.PIN)
                }
            BridgeFixtures
                .releaseStorage(showsTransferLines = entry != null)
                .copy(
                    storageState = BridgeReleaseStorageState.InStorage(pinned = isPinned),
                    storageActions = actions,
                    downloadStatus = status,
                )
        }

    private fun rows(): List<BridgeDownloadOp> =
        synchronized(lock) {
            queue.map { PreviewData.downloadOp(releaseId = it.releaseId, state = it.state, title = titles[it.releaseId]) }
        }

    private fun counts(): BridgeDownloadCounts =
        synchronized(lock) {
            BridgeFixtures.downloadCounts(
                queued = queue.count { it.state == BridgeDownloadState.Queued }.toUInt(),
                active = queue.count { it.state == BridgeDownloadState.Active }.toUInt(),
                failed = queue.count { it.state is BridgeDownloadState.Failed }.toUInt(),
                wait = if (paused && queue.isNotEmpty()) BridgeQueueWait.PAUSED else null,
            )
        }

    private fun indicator(): BridgeSyncIndicator =
        synchronized(lock) {
            BridgeSyncIndicator(
                moving = !paused && queue.any { it.state == BridgeDownloadState.Active },
                held = paused && queue.isNotEmpty(),
                failure = null,
            )
        }

    private fun line(): BridgeDownloadQueueActivity? =
        synchronized(lock) {
            if (queue.isEmpty()) {
                null
            } else {
                BridgeDownloadQueueActivity(
                    batch = BridgeTransferBatch(done = 0u, total = queue.size.toUInt()),
                    wait = if (paused) BridgeQueueWait.PAUSED else null,
                    paused = paused,
                )
            }
        }

    /** The album page's read of a release's storage opens: it owes the release's storage now and after each change. */
    fun watch(read: FakeReleaseStorageBandSubscription) {
        synchronized(lock) { storageReads += read }
    }

    /** The Downloads list's view and count of the queue, which open when the Pinning screen shows. */
    fun openList(): FakeDownloadList =
        FakeDownloadList(::rows).also {
            synchronized(lock) { lists += it }
        }

    /** The reads owe their new values, each only when it differs from what it last owed. */
    private fun changed() {
        storageReads.toList().forEach { it.read.reload() }
        lists.toList().forEach { it.changed() }
        val counts = counts()
        val indicator = indicator()
        val line = line()
        synchronized(lock) {
            if (counts != lastCounts) {
                lastCounts = counts
                downloadCounts.pulls.deliver(counts)
            }
            if (indicator != lastIndicator) {
                lastIndicator = indicator
                syncIndicator.deliver(indicator)
            }
            if (line != lastPinningLine) {
                lastPinningLine = line
                pinningLine.deliver(line)
            }
        }
    }
}

/**
 * The Downloads list as the bridge lists it over the queue's rows: a window that holds every row, which the screen
 * moves nowhere, and the rows' count. Each owes the queue's rows when it opens, and again each time they change.
 */
internal class FakeDownloadList(
    private val rows: () -> List<BridgeDownloadOp>,
) {
    private val windows = mutableListOf<FakeDownloadWindow>()
    private val counts = mutableListOf<FakeDownloadCount>()

    fun openView(): TransfersListViewSubscription = FakeDownloadWindow().also { windows += it }.also { it.deliver(rows()) }

    fun openCount(): TransfersListCountSubscription = FakeDownloadCount().also { counts += it }.also { it.deliver(rows().size) }

    fun changed() {
        val now = rows()
        counts.toList().forEach { it.deliver(now.size) }
        windows.toList().forEach { it.deliver(now) }
    }
}

internal class FakeDownloadWindow : TransfersListViewSubscription(TransfersNoHandle) {
    private val pulls = PullChannel<BridgeTransfersListView>()
    private var last: List<BridgeDownloadOp>? = null

    /** Owe the rows, unless they are the ones the window last owed. */
    fun deliver(rows: List<BridgeDownloadOp>) {
        if (rows == last) return
        last = rows
        pulls.deliver(BridgeTransfersListView(0UL, BridgeTransfersListRows.Downloads(rows)))
    }

    /** The window already holds every row, so the rows on view move nothing. */
    override fun setVisible(
        first: ULong,
        last: ULong,
    ) {}

    override suspend fun next(): BridgeTransfersListView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

internal class FakeDownloadCount : TransfersListCountSubscription(TransfersNoHandle) {
    private val pulls = PullChannel<BridgeTransfersListCount>()
    private var last: Int? = null

    /** Owe [size], unless it is the count the read last owed. */
    fun deliver(size: Int) {
        if (size == last) return
        last = size
        pulls.deliver(BridgeTransfersListCount(size.toULong(), size.toULong(), BridgeTransfersListCountExtra.None))
    }

    override suspend fun next(): BridgeTransfersListCount = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
