package fm.bae.app.data

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.app.BaeLogger
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListCount
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_transfers.BridgeTransfersListCount

private val logger = BaeLogger("bae.ListView")

/**
 * One delivery of a list's view: the rows of the window core keeps around the rows on screen, the first at [start].
 * [topRowMovedBy] is how many rows further down the list core has moved the row the screen keeps on top since the
 * delivery before.
 */
data class ListViewDelivery<Row>(
    val start: Int,
    val rows: List<Row>,
    val topRowMovedBy: Int = 0,
) {
    /** The position after the window's last row. */
    val end: Int get() = start + rows.size

    /** The row at [position], or null when the window doesn't hold it. */
    fun rowAt(position: Int): Row? = rows.getOrNull(position - start)
}

/** A move core made of the row a list's screen keeps on top: [position] is where that row is now. */
class TopRowMove(
    val position: Int,
)

/**
 * A live read of one list's view: core keeps one window of the list around the rows on screen, which [setVisible]
 * reports.
 */
interface ListViewRead<Row> : PulledSubscription<ListViewDelivery<Row>> {
    fun setVisible(rows: BridgeRowsOnScreen)
}

/** The count a list delivers, with the fields its component reads beside the number of rows. */
sealed interface LibraryListCount {
    val rows: ULong

    data class Library(
        val count: BridgeListCount,
    ) : LibraryListCount {
        override val rows get() = count.rows
    }

    data class Albums(
        val count: BridgeAlbumsListCount,
    ) : LibraryListCount {
        override val rows get() = count.rows
    }

    data class Transfers(
        val count: BridgeTransfersListCount,
    ) : LibraryListCount {
        override val rows get() = count.rows
    }

    /** The upcoming tracks' count, each row one track. */
    data class Upcoming(
        override val rows: ULong,
    ) : LibraryListCount
}

/** The reads of one list, the same for every list: its view, opened with the rows on screen, and its count. */
class ListReads<Row>(
    val view: (first: Int, last: Int) -> ListViewRead<Row>,
    val count: () -> PulledSubscription<LibraryListCount>,
    /** The album grid grouped by artist: each artist's heading with where its albums start. Other lists have none. */
    val sections: (() -> PulledSubscription<List<BridgeLibraryBrowseSection>>)? = null,
)

/**
 * The reads of a list a media browser shows a page at a time: each page, read live, and the list's count.
 */
class PageReads<Row>(
    /** The rows at the [limit] places from [offset], none past the list's end, read live. */
    val page: (offset: Int, limit: Int) -> PulledSubscription<List<Row>>,
    val count: () -> PulledSubscription<BridgeListCount>,
)

/**
 * One open list: its view and its count, each a live read. The list reports the rows on screen to core, which
 * moves and sizes the window it reads around them. Each read's latest answer is its value or its failure, which
 * the read's next value replaces. The list calls [onChange] after each delivery of the count or of the view, and
 * [onFailure] when either read fails. Its owner decides whether a call still counts, since a value can arrive after
 * the owner moved on to other reads.
 */
class OpenList<Row>(
    private val scope: CoroutineScope,
    private val reads: ListReads<Row>,
    private val onChange: () -> Unit,
    private val onFailure: (BridgeException) -> Unit,
) {
    /** The count's latest answer. */
    var count by mutableStateOf<LiveQueryState<LibraryListCount>>(LiveQueryState.Waiting)
        private set

    /** The view's latest answer. It stays after [stop]. */
    var view by mutableStateOf<LiveQueryState<ListViewDelivery<Row>>>(LiveQueryState.Waiting)
        private set

    /**
     * The latest move of the row the screen keeps on top; null until there is one. A value of its own, so that a screen
     * that follows the row runs only when there is a row to follow.
     */
    var topRowMove by mutableStateOf<TopRowMove?>(null)
        private set

    /**
     * How many positions a screen lays out: the count's rows, and no fewer than reach the last row the view delivered,
     * since the two answer apart; 0 until either answers with a value.
     */
    val positionCount: Int
        get() = maxOf(count.answer?.rows?.toInt() ?: 0, view.answer?.end ?: 0)

    /** Whether the count and the view have both answered with a value. */
    val answered: Boolean get() = count is LiveQueryState.Answered && view is LiveQueryState.Answered

    /** The failure of the count's or the view's latest read, while one stands. */
    val failure: BridgeException?
        get() = (count as? LiveQueryState.Failed)?.error ?: (view as? LiveQueryState.Failed)?.error

    private var viewRead: ListViewRead<Row>? = null
    private var shown: BridgeRowsOnScreen? = null
    private var countDeliveries: ScreenSubscription<LibraryListCount>? = null
    private var viewDeliveries: ScreenSubscription<ListViewDelivery<Row>>? = null
    private var stopped = false

    /** Open the count, and the view with the rows from [first] to [last] on screen. */
    fun start(
        first: Int,
        last: Int,
    ) {
        countDeliveries =
            ScreenSubscription(
                reads.count(),
                scope,
                onValue = {
                    count = LiveQueryState.Answered(it)
                    onChange()
                },
                onError = {
                    count = LiveQueryState.Failed(it)
                    onFailure(it)
                },
            )
        val opened = reads.view(first, last)
        viewRead = opened
        shown = BridgeRowsOnScreen(first.toULong(), last.toULong(), keepsTopRow = false)
        viewDeliveries =
            ScreenSubscription(
                opened,
                scope,
                onValue = {
                    view = LiveQueryState.Answered(it)
                    if (it.topRowMovedBy != 0) follow(it.topRowMovedBy)
                    onChange()
                },
                onError = {
                    view = LiveQueryState.Failed(it)
                    onFailure(it)
                },
            )
    }

    /** The rows [rows] are on screen now; the list tells core when they changed. */
    fun show(rows: BridgeRowsOnScreen) {
        if (stopped || shown == rows) return
        shown = rows
        viewRead?.setVisible(rows)
    }

    /** Core moved the row the screen keeps on top [by] rows further down the list, and the rows on screen with it. */
    private fun follow(by: Int) {
        val rows = shown?.takeIf { it.keepsTopRow }
        if (rows == null) {
            logger.warning("no kept row to move by $by: the rows on screen are $shown")
            return
        }
        // A report that crossed the value can name a row nearer the top than the one core moved.
        val first = (rows.first.toLong() + by).coerceAtLeast(0)
        val last = (rows.last.toLong() + by).coerceAtLeast(0)
        shown = rows.copy(first = first.toULong(), last = last.toULong())
        topRowMove = TopRowMove(first.toInt())
    }

    /** The row at [position], or null when the view's latest answer holds no row there. */
    fun rowAt(position: Int): Row? = view.answer?.rowAt(position)

    /** End every read. The view's latest answer stays in [view]. */
    fun stop() {
        stopped = true
        viewDeliveries?.stop()
        viewDeliveries = null
        countDeliveries?.stop()
        countDeliveries = null
    }
}

/**
 * The rows of a list the screen last reported, which the list [current] gives, the one whose reads run, is told. The
 * screen reports them only when they change, so they stand until [forget].
 */
class ReportedRows(
    private val current: () -> OpenList<*>?,
) {
    var rows: BridgeRowsOnScreen? = null
        private set

    /** The screen shows the rows [rows] now. */
    fun report(rows: BridgeRowsOnScreen) {
        this.rows = rows
        tell()
    }

    /** Tell the current list the rows, as after it opens. */
    fun tell() {
        rows?.let { current()?.show(it) }
    }

    fun forget() {
        rows = null
    }
}

internal fun BridgePeopleListCount.asListCount(): BridgeListCount =
    BridgeListCount(
        rows = rows,
        items = items,
        extra = BridgeListCountExtra.None,
    )
