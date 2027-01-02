package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_albums.BridgeReleaseDownloadStatus
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeReleaseStorageState
import uniffi.bae_bridge_shared.BridgeAwaitedOriginal
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeReleaseStorageAction
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeTransferWait
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeRingLine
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
    private val line: AnswerLine?,
    private val downloadCounts: FakeDownloadCountsSubscription,
    private val syncIndicator: FakeSyncIndicatorSubscription,
    private val pinningLine: FakePinningLineSubscription,
) {
    /** Whether Retry queues the pin again: it failed, or waits for an original. */
    private val BridgeDownloadState.stopped
        get() = this is BridgeDownloadState.Failed || this is BridgeDownloadState.Waiting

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

    private val owedCounts = OweOnChange(BridgeFixtures.downloadCounts()) { downloadCounts.pulls.deliver(it) }
    private val owedIndicator =
        OweOnChange(BridgeSyncIndicator(ring = null, held = false, metadataWaiting = false, failure = null, fullDisk = null)) {
            syncIndicator.deliver(it)
        }
    private val owedPinningLine = OweOnChange<BridgeDownloadQueueActivity?>(null) { pinningLine.deliver(it) }

    /** Whether the queue is paused. */
    var paused = false
        private set

    /** Why a pin that runs fails, or null while pins that run succeed. */
    @Volatile
    var failure: BridgeException? = null

    /** Whether core finds that each release stopped offering Unpin before its write, so an unpin runs on none. */
    @Volatile
    var unpinRunsOnNothing = false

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
            checkOffered(releaseId)
            queue += Entry(releaseId, BridgeDownloadState.Queued)
        }
    }

    /** The queued pin of [releaseId] comes to wait for [original], as when the computer that keeps it can't read it. */
    fun waitFor(
        original: BridgeAwaitedOriginal,
        releaseId: String,
    ) {
        synchronized(lock) {
            queue.single { it.releaseId == releaseId }.state = BridgeDownloadState.Waiting(original)
        }
        changed()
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
            releaseIds.forEach(::checkOffered)
            releaseIds.forEach { id -> if (queue.none { it.releaseId == id }) queue += Entry(id, BridgeDownloadState.Queued) }
            run()
        }

    fun cancelDownload(releaseId: String) = change(PinCall.CancelDownload(releaseId)) { queue.removeAll { it.releaseId == releaseId } }

    fun retryDownload(releaseId: String) =
        change(PinCall.RetryDownload(releaseId)) {
            queue.filter { it.releaseId == releaseId && it.state.stopped }.forEach { it.state = BridgeDownloadState.Queued }
            run()
        }

    fun setPaused(paused: Boolean) =
        change(PinCall.SetDownloadsPaused(paused)) {
            this.paused = paused
            run()
        }

    suspend fun unpin(releaseIds: List<String>): List<String> {
        var ran = emptyList<String>()
        val write: suspend () -> List<String> = {
            change(PinCall.UnpinReleases(releaseIds)) {
                releaseIds.forEach(::checkOffered)
                if (!unpinRunsOnNothing) {
                    releaseIds.forEach { pinned[it] = false }
                    ran = releaseIds
                }
            }
            ran
        }
        return line?.answerCall("unpinReleases", listOf(releaseIds), write) ?: write()
    }

    private fun checkOffered(releaseId: String) = check(releaseId in titles) { "$releaseId is not offered to pin" }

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
                    is BridgeDownloadState.Waiting -> BridgeReleaseDownloadStatus.Waiting(state.original)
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
            queue.map { PreviewData.downloadOp(releaseId = it.releaseId, state = it.state, title = titles.getValue(it.releaseId)) }
        }

    private fun counts(): BridgeDownloadCounts =
        synchronized(lock) {
            BridgeFixtures.downloadCounts(
                queued = queue.count { it.state == BridgeDownloadState.Queued }.toUInt(),
                active = queue.count { it.state == BridgeDownloadState.Active }.toUInt(),
                waiting = queue.count { it.state is BridgeDownloadState.Waiting }.toUInt(),
                failed = queue.count { it.state is BridgeDownloadState.Failed }.toUInt(),
                wait = if (paused) BridgeQueueWait.Transfer(BridgeTransferWait.Paused) else null,
            )
        }

    private fun indicator(): BridgeSyncIndicator =
        synchronized(lock) {
            BridgeSyncIndicator(
                ring =
                    BridgeActivityRing
                        .Fills(BridgeRingLine.PINNING)
                        .takeIf { !paused && queue.any { it.state == BridgeDownloadState.Active } },
                held = paused && queue.isNotEmpty(),
                metadataWaiting = false,
                failure = null,
                fullDisk = null,
            )
        }

    private fun line(): BridgeDownloadQueueActivity? =
        synchronized(lock) {
            if (queue.all { it.state.stopped }) {
                null
            } else {
                BridgeDownloadQueueActivity(
                    batch = BridgeTransferBatch(done = 0u, total = queue.size.toUInt()),
                    wait = if (paused) BridgeQueueWait.Transfer(BridgeTransferWait.Paused) else null,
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
        FakeDownloadList(::rows, line).also {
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
            owedCounts.owe(counts)
            owedIndicator.owe(indicator)
            owedPinningLine.owe(line)
        }
    }
}

/**
 * The Downloads list as the bridge lists it over the queue's rows: a window that holds every row, which the screen
 * moves nowhere, and the rows' count. Each owes the queue's rows when it opens, and again each time they change.
 */
internal class FakeDownloadList(
    private val rows: () -> List<BridgeDownloadOp>,
    private val line: AnswerLine?,
) {
    private val windows = mutableListOf<FakeDownloadWindow>()
    private val counts = mutableListOf<FakeDownloadCount>()

    fun openView(): TransfersListViewSubscription = FakeDownloadWindow(line).also { windows += it }.also { it.deliver(rows()) }

    fun openCount(): TransfersListCountSubscription = FakeDownloadCount(line).also { counts += it }.also { it.deliver(rows().size) }

    fun changed() {
        val now = rows()
        counts.toList().forEach { it.deliver(now.size) }
        windows.toList().forEach { it.deliver(now) }
    }
}

internal class FakeDownloadWindow(
    line: AnswerLine? = null,
) : TransfersListViewSubscription(TransfersNoHandle) {
    private val pulls = PullChannel<BridgeTransfersListView>(line)
    private val owed =
        OweOnChange<List<BridgeDownloadOp>> { pulls.deliver(BridgeTransfersListView(0UL, BridgeTransfersListRows.Downloads(it), 0L)) }

    /** Owe the rows, unless they are the ones the window last owed. */
    fun deliver(rows: List<BridgeDownloadOp>) = owed.owe(rows)

    /** The window already holds every row, so the rows on view move nothing. */
    override fun setVisible(rows: BridgeRowsOnScreen) {}

    override suspend fun next(): BridgeTransfersListView = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}

internal class FakeDownloadCount(
    line: AnswerLine? = null,
) : TransfersListCountSubscription(TransfersNoHandle) {
    private val pulls = PullChannel<BridgeTransfersListCount>(line)
    private val owed =
        OweOnChange<Int> { pulls.deliver(BridgeTransfersListCount(it.toULong(), it.toULong(), BridgeTransfersListCountExtra.None)) }

    /** Owe [size], unless it is the count the read last owed. */
    fun deliver(size: Int) = owed.owe(size)

    override suspend fun next(): BridgeTransfersListCount = pulls.next()

    override suspend fun cancel() = pulls.cancel()

    override fun close() = pulls.cancel()
}
