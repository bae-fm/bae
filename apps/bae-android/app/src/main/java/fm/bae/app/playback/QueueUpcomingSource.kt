package fm.bae.app.playback

import fm.bae.app.BaeLogger
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.data.Library
import fm.bae.app.data.ListReadSwitch
import fm.bae.app.data.ListReads
import fm.bae.app.data.OpenList
import fm.bae.app.data.answer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_shared.BridgeException

private val logger = BaeLogger("bae.QueueUpcoming")

/** Opens the reads of the context's upcoming tracks as a list, in the order the lane reads in: its own, or the shuffled
 *  one when `shuffled`. */
class QueueUpcomingSource(
    val reads: (shuffled: Boolean) -> ListReads<BridgeQueueEntry>,
) {
    constructor(handle: OpenLibraryHandle) : this(reads = { shuffled -> Library(handle).upcomingList(shuffled) })
}

/**
 * The context's tracks after the playing one, read as an [OpenList] in the order the lane reads in: one view whose
 * window core keeps around the rows on screen, and a count. The rows on screen are the places held with [hold], and
 * the tail reports them to the view, once for the holds and releases made together. The tail calls
 * [onChange] after each delivery. When the order changes, the list keeps showing the rows of the old order until
 * the new order's count and first rows arrive. A failed read ends the list, and the tail keeps its error in [failure]
 * until [retry] opens the list again.
 */
class UpcomingTail(
    private val source: QueueUpcomingSource,
    private val scope: CoroutineScope,
    private val onChange: () -> Unit,
) {
    private val mutableFailure = MutableStateFlow<BridgeException?>(null)

    /** Why the list stopped, until [retry] opens it again. */
    val failure: StateFlow<BridgeException?> = mutableFailure.asStateFlow()

    private val reads = ListReadSwitch<OrderReads> { it.stop() }
    private val shown: OrderReads? get() = reads.shown

    /** The tail's length as the shown count last said it; 0 until the count delivers and after it fails. */
    val total: Int
        get() =
            shown
                ?.list
                ?.count
                ?.answer
                ?.rows
                ?.toInt() ?: 0

    /** How many holds each place has: the rows on screen. */
    private val holds = mutableMapOf<Int, Int>()

    /** The report of the rows on screen to the view, while one waits to run. */
    private var report: Job? = null

    /** The rows the shown view's window holds, by index in the tail; none after the view's read failed. */
    fun entries(): Map<Int, BridgeQueueEntry> =
        shown
            ?.list
            ?.view
            ?.answer
            ?.let { window -> window.rows.mapIndexed { i, entry -> window.start + i to entry } }
            .orEmpty()
            .toMap()

    /**
     * Read the tail in `shuffled`'s order. A list open in the other order shows its rows until the new order
     * answers.
     */
    fun open(shuffled: Boolean) {
        if (mutableFailure.value == null) {
            if (reads.pending?.shuffled == shuffled) return
            if (shown?.shuffled == shuffled) {
                if (reads.pending != null) {
                    reads.dropPending()
                    follow()
                }
                return
            }
        }
        start(shuffled)
    }

    /** Keep the row at [index] read until the returned release runs. */
    fun hold(index: Int): () -> Unit {
        holds[index] = (holds[index] ?: 0) + 1
        follow()
        var released = false
        return {
            if (!released) {
                released = true
                val left = checkNotNull(holds[index]) { "released a hold never taken" } - 1
                if (left > 0) holds[index] = left else holds.remove(index)
                follow()
            }
        }
    }

    /** Open the list again after a failure stopped it. */
    fun retry() {
        val order = reads.current?.shuffled ?: return
        start(order)
    }

    /** Stop reading and forget the rows. */
    fun close() {
        reads.close()
        mutableFailure.value = null
    }

    /** Open the reads of `shuffled`'s order. */
    private fun start(shuffled: Boolean) {
        mutableFailure.value = null
        val fresh = OrderReads(shuffled)
        reads.open(fresh)
        val first = holds.keys.minOrNull() ?: 0
        fresh.list.start(first, holds.keys.maxOrNull() ?: first)
    }

    /**
     * The rows on screen changed: tell the view, which core keeps its window around, after the holds and releases
     * made with this one. The rows of a frame take theirs one at a time, and told of each, core could place a window
     * for a part of the screen, and the screen would draw that window first only when core was fast enough.
     */
    private fun follow() {
        if (report?.isActive == true) return
        report =
            scope.launch(Dispatchers.Main) {
                val following = reads.current ?: return@launch
                val first = holds.keys.minOrNull() ?: return@launch
                following.list.show(first, holds.keys.max())
            }
    }

    private fun changed(answer: OrderReads) {
        if (reads.answered(answer, answer.list.answered)) onChange()
    }

    private fun failed(
        error: BridgeException,
        answer: OrderReads,
    ) {
        if (!reads.contains(answer)) return
        logger.error("upcoming queue read failed", error)
        reads.dropPending()
        shown?.stop()
        mutableFailure.value = error
        onChange()
    }

    /** The reads of the tail in one order. */
    private inner class OrderReads(
        val shuffled: Boolean,
    ) {
        val list = OpenList(scope, source.reads(shuffled), { changed(this) }, { failed(it, this) })

        /** End every read; the rows the view last delivered stay. */
        fun stop() = list.stop()
    }
}
