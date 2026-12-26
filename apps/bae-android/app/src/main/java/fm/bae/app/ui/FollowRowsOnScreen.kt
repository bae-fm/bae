package fm.bae.app.ui

import androidx.compose.foundation.gestures.ScrollScope
import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.lazy.LazyLayoutScrollScope
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridItemInfo
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyLayoutScrollScope
import androidx.compose.foundation.lazy.layout.LazyLayoutScrollScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.node.Ref
import fm.bae.app.data.ListBrowserPageStore
import fm.bae.app.data.TopRowMovedBy
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filterNotNull
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

/**
 * [FollowRowsOnScreen] for the list of [page], whose rows start at the item [itemsAbove] of [listState] and run to
 * its end.
 */
@Composable
fun FollowPageRows(
    page: ListBrowserPageStore<*, *>,
    listState: LazyListState,
    followed: RowsFollowed,
    itemsAbove: Int = 0,
    staysAtTop: Boolean = false,
) {
    FollowRowsOnScreen(
        listState = listState,
        followed = followed,
        topRowMovedBy = { page.topRowMovedBy },
        position = { item -> (item.index - itemsAbove).takeIf { it >= 0 } },
        item = { position -> position + itemsAbove },
        staysAtTop = staysAtTop,
        report = page::reportRowsOnScreen,
    )
}

/**
 * Tells a list which of its rows show in [listState], and keeps the top one where it is as rows come or go above it.
 * The list takes the modifier of [followed].
 *
 * [position] gives the place in core's order of the row an item draws, or null for an item that draws none, and [item]
 * gives the item that draws the row at a place. A list can draw some rows in an order core does not have: [moved] says
 * which items draw them, and the list reports and keeps the other rows. The list keeps its top row
 * while the first item on screen draws a row, except that a list that [staysAtTop] keeps none while it is at its top,
 * so a row that arrives above the first one shows. [topRowMovedBy] is that of the value the list draws. When the next
 * value says the kept row moved, or [movesTakenOff] counts that the list took those rows back to core's order over the
 * same list, the list scrolls to keep the row it has on top, at the offset it has, in the frame that first draws it.
 */
@Composable
fun FollowRowsOnScreen(
    listState: LazyListState,
    followed: RowsFollowed,
    topRowMovedBy: () -> TopRowMovedBy?,
    position: (LazyListItemInfo) -> Int?,
    item: (Int) -> Int,
    staysAtTop: Boolean = false,
    moved: (LazyListItemInfo) -> Boolean = { false },
    movesTakenOff: () -> Int = { 0 },
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    fun rowsOnScreen(): BridgeRowsOnScreen? {
        val items = listState.layoutInfo.visibleItemsInfo
        val rows = items.filterNot(moved).mapNotNull(position)
        if (rows.isEmpty()) return null
        return BridgeRowsOnScreen(
            first = rows.first().toULong(),
            last = rows.last().toULong(),
            keepsTopRow = position(items.first()) != null && !(staysAtTop && !listState.canScrollBackward),
        )
    }
    FollowRows(
        state = listState,
        followed = followed,
        topRowMovedBy = topRowMovedBy,
        arrangement = movesTakenOff,
        rowsOnScreen = { rowsOnScreen() },
        keep = {
            rowsOnScreen()?.takeIf { it.keepsTopRow }?.let { rows ->
                val item = listState.layoutInfo.visibleItemsInfo.first { !moved(it) && position(it) != null }
                KeptRow(position = rows.first.toInt(), offset = item.offset)
            }
        },
        // Rows that a drag moved and core did not can take the kept row's item with them. Another list's rows are at
        // its own places.
        itemOf = { row, sameList -> if (sameList) item(row) else null },
        request = listState::requestScrollToItem,
        inside = { scroll -> LazyLayoutScrollScope(listState, scroll) },
        report = report,
    )
}

/**
 * Where the rows are among a grid's items, in which a heading comes before the row at each of [headingsBefore], places
 * in the list in their order. A grid without headings has none.
 */
data class GridRows(
    private val headingsBefore: List<Int>,
) {
    private val headings = headingsBefore.mapIndexed { index, position -> position + index }

    /** The item of the row at [position]. */
    fun item(position: Int): Int = position + headingsBefore.count { it <= position }

    /** The position of the row that the item [item] draws. */
    fun position(item: Int): Int = item - headings.count { it < item }
}

/**
 * [FollowRowsOnScreen] for a grid, which keeps the line of its first row on screen at its height, in whichever column
 * the row then is, as rows or headings come or go above it. [rows] places the rows among the items, and [isRow] says
 * which items draw one, which a heading doesn't. The grid keeps a row while it is below its top.
 */
@Composable
fun FollowGridRowsOnScreen(
    gridState: LazyGridState,
    followed: RowsFollowed,
    topRowMovedBy: () -> TopRowMovedBy?,
    rows: () -> GridRows,
    isRow: (LazyGridItemInfo) -> Boolean,
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    FollowRows(
        state = gridState,
        followed = followed,
        topRowMovedBy = topRowMovedBy,
        arrangement = rows,
        rowsOnScreen = { places ->
            val shown =
                gridState.layoutInfo.visibleItemsInfo
                    .filter(isRow)
                    .map { places.position(it.index) }
            if (shown.isEmpty()) {
                null
            } else {
                BridgeRowsOnScreen(
                    first = shown.first().toULong(),
                    last = shown.last().toULong(),
                    keepsTopRow = gridState.canScrollBackward,
                )
            }
        },
        keep = { places ->
            // A heading can be the first item, so the kept row's own offset places it, and a layout that shows
            // headings alone has no line to keep. At its top the grid keeps no row and stays there.
            gridState.layoutInfo.visibleItemsInfo
                .firstOrNull(isRow)
                ?.takeIf { gridState.canScrollBackward }
                ?.let { KeptRow(position = places.position(it.index), offset = it.offset.y) }
        },
        itemOf = { row, _ -> rows().item(row) },
        request = gridState::requestScrollToItem,
        inside = { scroll -> LazyLayoutScrollScope(gridState, scroll) },
        report = report,
    )
}

/**
 * Reports what [rowsOnScreen] reads from the layout of [state] as it changes, with the [topRowMovedBy] of the value
 * that layout draws, and moves the layout to the kept row before it first draws a value whose kept row moved, or a new
 * [arrangement] of the items. [keep] reads the row that the layout on screen keeps, if it keeps one. [rowsOnScreen]
 * and [keep] take the arrangement of the items that layout draws. [itemOf] gives the item to move to for the kept row's
 * new place, given whether the value is of the list the layout draws, or null to stay.
 *
 * The layout reads the value itself, so it can lay out a new one before anything composes. The move comes before the
 * first of a scroll, a layout and a composition to find the new value. A scroll moves the layout from [inside] it, and
 * goes on. The others [request] the move, for which Compose ends a fling, but a fling scrolls on each frame before the
 * frame composes and lays out.
 */
@Composable
private fun <A : Any> FollowRows(
    state: ScrollableState,
    followed: RowsFollowed,
    topRowMovedBy: () -> TopRowMovedBy?,
    arrangement: () -> A,
    rowsOnScreen: (A) -> BridgeRowsOnScreen?,
    keep: (A) -> KeptRow?,
    itemOf: (row: Int, sameList: Boolean) -> Int?,
    request: (item: Int, scrolledBy: Int) -> Unit,
    inside: (ScrollScope) -> LazyLayoutScrollScope,
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    val current = Drawn(topRowMovedBy(), arrangement())
    val drawn = remember(state) { Ref<Drawn<A>>().apply { value = current } }
    LaunchedEffect(state, report) {
        // Of the list's values, only the layout is read, so that no report names the rows of one delivery at the places
        // of another. The layout is that of the value [drawn] names.
        snapshotFlow {
            val (value, drawnArrangement) = checkNotNull(drawn.value)
            rowsOnScreen(drawnArrangement)?.let { rows -> rows to value }
        }.filterNotNull()
            .distinctUntilChanged()
            .collect { (rows, value) -> report(rows, value) }
    }

    // The next layout draws [next]: moves it with [move] to where that has [kept].
    fun follow(
        next: Drawn<A>,
        kept: KeptRow?,
        move: (item: Int, scrolledBy: Int) -> Unit,
    ) {
        val last = checkNotNull(drawn.value)
        drawn.value = next
        val by = next.movedBy?.since(last.movedBy) ?: 0
        if (kept == null || (by == 0 && next.arrangement == last.arrangement)) return
        itemOf((kept.position + by).coerceAtLeast(0), next.movedBy?.list === last.movedBy?.list)
            ?.let { item -> move(item, -kept.offset) }
    }

    // Read while this composes, before any item's effect records what the next layout draws. Unobserved, so that no
    // scroll composes this again.
    val kept = Snapshot.withoutReadObservation { keep(checkNotNull(drawn.value).arrangement) }

    // Moves the layout with [move] if it is about to draw a value that has not composed.
    fun followUncomposed(move: (item: Int, scrolledBy: Int) -> Unit) {
        val next = Drawn(topRowMovedBy(), arrangement())
        val last = checkNotNull(drawn.value)
        if (next != last) follow(next, keep(last.arrangement), move)
    }
    // Before the frame's measure, so no frame draws the delivery's rows where the kept row was.
    SideEffect {
        // Unobserved, so that no scroll runs this again.
        Snapshot.withoutReadObservation { follow(current, kept, request) }
        followed.followBeforeScroll = { followUncomposed(inside(state.scrollInProgress())::snapToItem) }
        followed.followBeforeLayout = { followUncomposed(request) }
    }
}

/** The scope of the scroll in progress, for a caller that the scroll runs, such as a [NestedScrollConnection]. */
private fun ScrollableState.scrollInProgress() =
    object : ScrollScope {
        override fun scrollBy(pixels: Float): Float = dispatchRawDelta(pixels)
    }

/** What a layout draws: the value whose [TopRowMovedBy] is [movedBy], with its items in [arrangement]. */
private data class Drawn<A : Any>(
    val movedBy: TopRowMovedBy?,
    val arrangement: A,
)

/** A row the list keeps: its [position] in core's order, and its item's [offset] from the list's top. */
private class KeptRow(
    val position: Int,
    val offset: Int,
)
