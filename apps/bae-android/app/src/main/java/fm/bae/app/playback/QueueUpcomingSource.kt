package fm.bae.app.playback

import fm.bae.app.BaeLogger
import fm.bae.app.OpenLibraryHandle
import fm.bae.app.data.Library
import fm.bae.app.data.ListReadSwitch
import fm.bae.app.data.ListReads
import fm.bae.app.data.ListViewDelivery
import fm.bae.app.data.OpenList
import fm.bae.app.data.ReportedRows
import fm.bae.app.data.TopRowMovedBy
import fm.bae.app.data.answer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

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
 * window core keeps around the rows on screen, which the screen reports with [show], and a count. The tail calls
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

    /** The tail's length, as [OpenList.positionCount] says; 0 until the reads deliver and after they fail. */
    val total: Int get() = shown?.list?.positionCount ?: 0

    /** The shown view's latest delivery, at indexes in the tail; null until it delivers and after it fails. */
    val delivery: ListViewDelivery<BridgeQueueEntry>? get() = shown?.list?.view?.answer

    /** How far the shown list has moved its top row, as of [delivery]; null while there is no list. */
    val topRowMovedBy: TopRowMovedBy? get() = shown?.list?.topRowMovedBy

    private val onScreen = ReportedRows { reads.current?.list }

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
                    onScreen.tell()
                }
                return
            }
        }
        start(shuffled)
    }

    /** The screen shows the tail's rows [rows] now, drawn from the value [drawn]; null before it drew one. */
    fun show(
        rows: BridgeRowsOnScreen,
        drawn: TopRowMovedBy? = null,
    ) = onScreen.report(rows, drawn)

    /** Open the list again after a failure stopped it. */
    fun retry() {
        val order = reads.current?.shuffled ?: return
        start(order)
    }

    /**
     * Stop reading and forget the rows read. The rows on screen stand, since the screen reports them only when they
     * change: a list opened while it still shows the tail, as when a context follows none, is told of them.
     */
    fun close() {
        reads.close()
        mutableFailure.value = null
    }

    /** The screen no longer shows the tail: [close] it, and forget the rows on screen. */
    fun hide() {
        close()
        onScreen.forget()
    }

    /** Open the reads of `shuffled`'s order. */
    private fun start(shuffled: Boolean) {
        mutableFailure.value = null
        val fresh = OrderReads(shuffled)
        reads.open(fresh)
        fresh.list.start(onScreen.rows?.first?.toInt() ?: 0, onScreen.rows?.last?.toInt() ?: 0)
        onScreen.tell()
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
