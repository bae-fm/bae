package fm.bae.app.ui.playback

import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.data.TopRowMovedBy
import fm.bae.app.playback.QueueContext
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueLane

/**
 * The lanes as the sheet shows them: core's read of each, with the moves of a drag drawn over a lane
 * until the reorder the drag sent returns. Neither lane takes a value of the queue from a drag's lift to
 * its release. QueueOrder keeps a lane's moves on screen until core returns their reorder. When the
 * reorder returns, moved or not, the lane shows core's read again, which shows the order the queue's
 * tables hold. A bug QueueOrder finds in its own bookkeeping goes to [reportBug], with the operation that found it.
 */
class QueueOrder(
    private val reportBug: (operation: String, error: Throwable) -> Unit,
) {
    val manual = mutableStateListOf<BridgeQueueEntry>()
    val context = ContextLaneOrder()

    /** How many of each lane's reorders have not returned yet, counting the drag in progress. */
    private val holds = mutableMapOf<BridgeQueueLane, Int>()

    /** The last value [apply] took, which a reorder's return or a drag's release shows. */
    private var latest: QueueValue? = null

    /** The row the person is dragging, or null when no drag runs. */
    private var drag: QueueDrag? = null

    /** What the sheet draws of each row it has on screen now, by entry id. */
    private val placed = mutableMapOf<String, PlacedRow>()

    /** The sheet draws the row [entryId] as [row], which [rowAt] gave for its place. */
    fun placed(
        entryId: String,
        row: PlacedRow,
    ) {
        placed[entryId] = row
    }

    /** The row the sheet shows at [place], as the lane is now. */
    fun rowAt(place: RowPlace): PlacedRow =
        when (place.lane) {
            BridgeQueueLane.MANUAL -> PlacedRow.UpNext(place.position)
            BridgeQueueLane.CONTEXT -> PlacedRow.PlayingFrom(place.position, context.coreIndexAt(place.position))
        }

    /** Where the sheet draws the row [entryId], or null while it draws no such row. */
    fun placeOf(entryId: String): RowPlace? = placed[entryId]?.place

    /**
     * The tail index in core's read of the row [entryId] as the sheet drew it; null while it draws no such row, and
     * for a row of Up Next.
     */
    fun coreIndexOf(entryId: String): Int? = (placed[entryId] as? PlacedRow.PlayingFrom)?.coreIndex

    /** The sheet no longer draws the row [entryId]. */
    fun unplaced(entryId: String) {
        placed.remove(entryId)
    }

    /**
     * The person lifted the row [entryId] to drag it from where the sheet draws it now: the lanes take no value until
     * [released]. [topRow] is asked at a lift of a row of what's playing from: the tail index in core's read of the
     * first of its rows on screen, which the lane keeps from now ([ContextLaneOrder.lift]). A lift of a row of
     * Up next keeps none, since the screen then has no row of what's playing from on top.
     */
    fun lifted(
        entryId: String,
        topRow: () -> Int,
    ) {
        val place = placeOf(entryId)
        if (place == null) {
            // The person can lift only a row that the sheet draws, so a lift of another is a bug here.
            reportBug(
                "lift a row of the queue",
                IllegalStateException("QueueOrder draws no row of the lifted entry"),
            )
            return
        }
        drag = QueueDrag(DraggedRow(entryId, place))
        if (place.lane == BridgeQueueLane.CONTEXT) context.lift(place.position, topRow())
    }

    /**
     * A step of the drag put the dragged row beside the row [onto]: move it to [onto]'s place and return
     * where it then sits. A step onto anything but a row of the dragged row's lane (a section header, a
     * row of the other lane, a row not read yet) moves nothing and returns null. The sheet tells core
     * nothing until the drag ends: [released] returns the one reorder the drag's steps made, and
     * QueueOrder holds the lane from the first step so that core's read cannot undo the steps before that
     * reorder returns.
     */
    fun step(onto: String): DraggedRow? {
        val drag = drag
        val from = drag?.row?.place
        val to = placeOf(onto)?.takeIf { it.lane == from?.lane && it != from }
        if (drag == null || from == null || to == null) return null
        when (to.lane) {
            BridgeQueueLane.MANUAL -> manual.add(to.position, manual.removeAt(from.position))
            BridgeQueueLane.CONTEXT -> context.move(from.position, to.position)
        }
        if (!drag.moved) moveSent(to.lane)
        drag.row = DraggedRow(drag.row.entryId, to)
        drag.moved = true
        return drag.row
    }

    /**
     * The drag ended: a lane with no reorder out shows core's read again. Returns the reorder to send core, with
     * the entries of the rows beside the dragged row as the drag left them, or null when it moved nothing.
     */
    fun released(): LaneDrop? {
        val ended = drag
        drag = null
        val drop =
            ended?.takeIf { it.moved }?.row?.let { row ->
                val (lane, position) = row.place
                LaneDrop(
                    row.entryId,
                    lane,
                    above = entryIdAt(lane, position - 1),
                    below = entryIdAt(lane, position + 1),
                )
            }
        show()
        return drop
    }

    /** The entry of the row shown at [position] of [lane], null where there is no row or it is not read. */
    private fun entryIdAt(
        lane: BridgeQueueLane,
        position: Int,
    ): String? =
        when (lane) {
            BridgeQueueLane.MANUAL -> manual.getOrNull(position)?.entryId
            BridgeQueueLane.CONTEXT -> context.itemAt(position)?.entryId
        }

    /** Hold [lane] until the reorder of one of its rows returns. The drag's first step calls this. */
    private fun moveSent(lane: BridgeQueueLane) {
        holds[lane] = (holds[lane] ?: 0) + 1
    }

    /**
     * A reorder of a row of [lane] returned, whether it moved the row, moved nothing or failed: the lane
     * shows core's read, unless core has not yet returned a later drag's reorder, whose moves stay.
     */
    fun reorderReturned(lane: BridgeQueueLane) {
        val waiting = holds[lane]
        if (waiting == null) {
            // Every reorder the sheet sends holds its lane first, so a return with no hold is a bug here.
            reportBug(
                "return a reorder of a $lane row",
                IllegalStateException("QueueOrder holds no reorder of the $lane lane"),
            )
            return
        }
        if (waiting > 1) {
            holds[lane] = waiting - 1
            return
        }
        holds.remove(lane)
        show()
    }

    /** Take the queue. A lane shows core's read while no drag runs and no reorder holds it. */
    fun apply(
        manual: List<BridgeQueueEntry>,
        context: QueueContext?,
    ) {
        latest = QueueValue(manual, context)
        show()
    }

    private fun show() {
        val value = latest ?: return
        if (drag != null) return
        for (lane in BridgeQueueLane.entries) {
            if (lane !in holds) reseed(lane, value)
        }
    }

    private fun reseed(
        lane: BridgeQueueLane,
        value: QueueValue,
    ) {
        when (lane) {
            BridgeQueueLane.MANUAL -> {
                if (manual.toList() != value.manual) {
                    manual.clear()
                    manual.addAll(value.manual)
                }
            }

            BridgeQueueLane.CONTEXT -> {
                context.seed(value.context)
            }
        }
    }
}

/** One value of the queue as [QueueOrder.apply] took it. */
private class QueueValue(
    val manual: List<BridgeQueueEntry>,
    val context: QueueContext?,
)

/**
 * The context lane as the sheet shows it: the queue's context, sized to its whole tail and read
 * per row, with the moves of the drag in progress laid over it. A row that is not read yet is
 * null.
 */
class ContextLaneOrder {
    private var source by mutableStateOf<QueueContext?>(null)

    /** Each move of the drag in progress, in order, by displayed position. */
    private val moves = mutableStateListOf<LaneMove>()

    val size: Int
        get() = source?.upcomingTotal ?: 0

    /** What the context plays from, which labels its section; null when nothing plays from a context. */
    val kind: BridgePlaybackSourceKind?
        get() = source?.kind

    /** The tail index in core's read of the row the lane keeps; null while it keeps none. */
    private var keptIndex by mutableStateOf<Int?>(null)

    /**
     * The row the lane keeps from a drag's lift until it shows core's read again, which the screen keeps where it
     * is then, however far the person has scrolled from it; null while the lane keeps none.
     */
    val keptRow: KeptLaneRow?
        get() =
            keptIndex?.let { index ->
                KeptLaneRow(index, positionOf(index))
            }

    /** How many times the lane has taken a drag's moves off to show core's order. */
    var movesTakenOff by mutableIntStateOf(0)
        private set

    /** Show [context] from its first row, with no moves over it. */
    fun seed(context: QueueContext?) {
        source = context
        keptIndex = null
        if (moves.isNotEmpty()) {
            moves.clear()
            movesTakenOff++
        }
    }

    /** How far the tail's top row has moved, as of the context the lane shows. */
    val topRowMovedBy: TopRowMovedBy? by derivedStateOf { source?.topRowMovedBy }

    /** The row shown at [index], or null while it is not read. */
    fun itemAt(index: Int): BridgeQueueEntry? = source?.itemAt(coreIndexAt(index))

    /** The position the lane shows the row at, which core's read has at the tail index [index]. */
    private fun positionOf(index: Int): Int = moves.fold(index) { at, move -> move.destinationOf(at) }

    /** The tail index in core's read of the row shown at [index], undoing the drag's moves. */
    fun coreIndexAt(index: Int): Int = moves.asReversed().fold(index) { at, move -> move.sourceOf(at) }

    /**
     * The person lifted the row shown at [lifted]: keep [top], the tail index in core's read of the first row on
     * screen ([keptRow]). A lift of another row before the lane shows core's read again keeps the same row.
     */
    fun lift(
        lifted: Int,
        top: Int,
    ) {
        // A drag that takes the top row itself steps onto a row below it, so the next row down stays.
        if (keptIndex == null) keptIndex = if (top == coreIndexAt(lifted)) top + 1 else top
    }

    /** Move the row shown at [from] to [to], as a step of a drag does. */
    fun move(
        from: Int,
        to: Int,
    ) {
        moves.add(LaneMove(from, to))
    }
}

/** Where the sheet draws a row: its [lane], and its [position] among the lane's rows as drawn now. */
data class RowPlace(
    val lane: BridgeQueueLane,
    val position: Int,
)

/** The row what's playing from keeps: its tail [index] in core's read, and the [position] the lane shows it at. */
data class KeptLaneRow(
    val index: Int,
    val position: Int,
)

/** A row as the sheet draws it, at its [place]. */
sealed interface PlacedRow {
    val place: RowPlace

    /** A row of Up Next, whose rows the sheet does not follow. */
    data class UpNext(
        val position: Int,
    ) : PlacedRow {
        override val place get() = RowPlace(BridgeQueueLane.MANUAL, position)
    }

    /** A row of what's playing from, which core's read has at the tail index [coreIndex]. */
    data class PlayingFrom(
        val position: Int,
        val coreIndex: Int,
    ) : PlacedRow {
        override val place get() = RowPlace(BridgeQueueLane.CONTEXT, position)
    }
}

/** The row of the entry [entryId] under a drag, and the [place] the sheet draws it at now. */
data class DraggedRow(
    val entryId: String,
    val place: RowPlace,
)

/**
 * The reorder a drag sends core: the entry [entryId] of [lane], and the entries of the rows the drag left
 * [above] and [below] it, each null where there is no row or it is not read.
 */
data class LaneDrop(
    val entryId: String,
    val lane: BridgeQueueLane,
    val above: String?,
    val below: String?,
)

/** The row the person is dragging, where it sits now, and whether a step has moved it. */
private class QueueDrag(
    var row: DraggedRow,
    var moved: Boolean = false,
)

/** One row taken out at [from] and put back at [to], both positions in the lane as it was shown. */
internal data class LaneMove(
    val from: Int,
    val to: Int,
) {
    /** The position, before this move, of the row shown at [index] after it. */
    fun sourceOf(index: Int): Int =
        when {
            index == to -> from
            from < to && index in from until to -> index + 1
            to < from && index in (to + 1)..from -> index - 1
            else -> index
        }

    /** The position, after this move, of the row shown at [index] before it: the source of the move back. */
    fun destinationOf(index: Int): Int = LaneMove(from = to, to = from).sourceOf(index)
}
