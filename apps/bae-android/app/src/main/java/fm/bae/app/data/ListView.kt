package fm.bae.app.data

import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge_album_grid.BridgeAlbumGridWindowGroup
import uniffi.bae_bridge_album_grid.bridgeAlbumGridWindowSection
import uniffi.bae_bridge_albums.BridgeAlbumsListCount
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_people.BridgeMembershipDiscogsPages
import uniffi.bae_bridge_people.BridgePeopleListCount
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_transfers.BridgeTransfersListCount

/** Where a section of a person's page ends, as a delivery of its list's rows says. */
sealed interface PersonSectionEnd {
    /** The page the Discogs data notice at the end of the whole list opens, while it has one. */
    val wholeListDiscogsPage: Uri?

    /** The page shows the list's first [rows] rows. */
    data class Shown(
        val rows: Int,
    ) : PersonSectionEnd {
        override val wholeListDiscogsPage: Uri? get() = null
    }

    /** An album or role section of [rows] albums, the library's and those it lacks. */
    data class Listed(
        val rows: Int,
        override val wholeListDiscogsPage: Uri?,
    ) : PersonSectionEnd

    /** A membership section of [rows] people, with where its Discogs data notices lead. */
    data class Members(
        val rows: Int,
        val discogs: BridgeMembershipDiscogsPages,
    ) : PersonSectionEnd {
        override val wholeListDiscogsPage: Uri? get() = discogs.seeAll
    }
}

/**
 * One delivery of a list's view: the rows of the window core keeps around the rows on screen, the first at [start].
 * [topRowMovedBy] is how many rows further down the list core has moved the row the screen keeps on top since the
 * delivery before. [sectionEnd] is where the section of a person's page that the list is ends, which only the delivery
 * of such a section's list says. [groups] are the artists' groups the rows are in, which only the album grid grouped by
 * artist has.
 */
data class ListViewDelivery<Row>(
    val start: Int,
    val rows: List<Row>,
    val topRowMovedBy: Int = 0,
    val sectionEnd: PersonSectionEnd? = null,
    val groups: List<BridgeAlbumGridWindowGroup> = emptyList(),
) {
    /** The position after the window's last row. */
    val end: Int get() = start + rows.size

    /** The row at [position], or null when the window doesn't hold it. */
    fun rowAt(position: Int): Row? = rows.getOrNull(position - start)

    /** The artist in whose group the row at [position] is, among [groups]; null in a list without groups. */
    fun sectionAt(position: Int): String? =
        if (groups.isEmpty()) null else bridgeAlbumGridWindowSection(groups, position.toULong())
}

/**
 * How many [rows] further down [list] core has moved the row the screen keeps on top since the list opened. The
 * difference between two of one list is how far that row moved between them, so a screen that skips values finds every
 * move in the next one it reads. Two lists' rows don't compare, as when another order replaces one.
 */
data class TopRowMovedBy(
    val list: OpenList<*>,
    val rows: Int,
) {
    /** How far the row moved from [earlier] to this; 0 when [earlier] is of another list, or there is none. */
    fun since(earlier: TopRowMovedBy?): Int = if (earlier?.list === list) rows - earlier.rows else 0
}

/** The same rows [by] places further down the list, none before its first. */
private fun BridgeRowsOnScreen.movedBy(by: Int): BridgeRowsOnScreen =
    copy(
        first = (first.toLong() + by).coerceAtLeast(0).toULong(),
        last = (last.toLong() + by).coerceAtLeast(0).toULong(),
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
     * How far core has moved the row the screen keeps on top, as of [view]'s latest answer. A value of its own, so that
     * a screen that follows the row runs only when the row moved.
     */
    var topRowMovedBy by mutableStateOf(TopRowMovedBy(this, 0))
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
        topRowMovedBy = TopRowMovedBy(this, topRowMovedBy.rows + by)
        // A report that the screen keeps no top row can cross a value that moved one: core takes such a report's
        // positions as they are.
        shown = shown?.let { if (it.keepsTopRow) it.movedBy(by) else it }
    }

    /** The row at [position], or null when the view's latest answer holds no row there. */
    fun rowAt(position: Int): Row? = view.answer?.rowAt(position)

    /** The artist in whose group the latest answer has the row at [position], as [ListViewDelivery.sectionAt] says. */
    fun sectionAt(position: Int): String? = view.answer?.sectionAt(position)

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
 * The [rows] on screen, drawn from the value whose [TopRowMovedBy] is [from]; null for a list that keeps no top row.
 */
private class DrawnRows(
    val rows: BridgeRowsOnScreen,
    val from: TopRowMovedBy?,
)

/**
 * The rows of a list the screen last reported, which the list [current] gives, the one whose reads run, is told. The
 * screen reports them only when they change, so they stand until [forget].
 */
class ReportedRows(
    private val current: () -> OpenList<*>?,
) {
    private var reported: DrawnRows? = null

    /** The rows last reported, at their places in the value the screen drew them from. */
    val rows: BridgeRowsOnScreen? get() = reported?.rows

    /** The screen shows the rows [rows] now, drawn from the value [drawn]; null for a list that keeps no top row. */
    fun report(
        rows: BridgeRowsOnScreen,
        drawn: TopRowMovedBy?,
    ) {
        reported = DrawnRows(rows, drawn)
        tell()
    }

    /**
     * Tell the current list the rows, as after it opens, at their places in the value it delivered last, which core
     * takes a report to name. A screen that has yet to draw that value names them where they were.
     */
    fun tell() {
        val reported = reported ?: return
        val list = current() ?: return
        list.show(reported.rows.movedBy(list.topRowMovedBy.since(reported.from)))
    }

    fun forget() {
        reported = null
    }
}

internal fun BridgePeopleListCount.asListCount(): BridgeListCount =
    BridgeListCount(
        rows = rows,
        items = items,
        extra = BridgeListCountExtra.None,
    )
