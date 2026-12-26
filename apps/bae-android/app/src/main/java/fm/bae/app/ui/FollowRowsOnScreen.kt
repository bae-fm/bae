package fm.bae.app.ui

import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridItemInfo
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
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
    itemsAbove: Int = 0,
    staysAtTop: Boolean = false,
) {
    FollowRowsOnScreen(
        listState = listState,
        topRowMovedBy = { page.topRowMovedBy },
        position = { item -> (item.index - itemsAbove).takeIf { it >= 0 } },
        item = { position -> position + itemsAbove },
        staysAtTop = staysAtTop,
        report = page::reportRowsOnScreen,
    )
}

/**
 * Tells a list which of its rows show in [listState], and keeps the top one where it is as rows come or go above it.
 *
 * [position] gives the place in the list of the row an item draws, or null for an item that draws none, and [item]
 * gives the item that draws the row at a place. The list keeps its top row while the first item on screen draws a row,
 * except that a list that [staysAtTop] keeps none while it is at its top, so a row that arrives above the first one
 * shows. [topRowMovedBy] is that of the value the list draws. When the next value says the kept row moved, the list
 * scrolls to keep the row it has on top, at the offset it has, in the frame that first draws that value: to the place
 * [placeNow] finds in that value for the item's key, else as many rows further as the kept row moved. While
 * [reordered], the list draws its rows in an order core does not have, so it keeps none.
 */
@Composable
fun FollowRowsOnScreen(
    listState: LazyListState,
    topRowMovedBy: () -> TopRowMovedBy?,
    position: (LazyListItemInfo) -> Int?,
    item: (Int) -> Int,
    staysAtTop: Boolean = false,
    reordered: () -> Boolean = { false },
    placeNow: (key: Any) -> Int? = { null },
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    fun rowsOnScreen(): BridgeRowsOnScreen? {
        val items = listState.layoutInfo.visibleItemsInfo
        val rows = items.mapNotNull(position)
        if (rows.isEmpty()) return null
        return BridgeRowsOnScreen(
            first = rows.first().toULong(),
            last = rows.last().toULong(),
            keepsTopRow = position(items.first()) != null && !(staysAtTop && !listState.canScrollBackward),
        )
    }
    FollowRows(
        state = listState,
        topRowMovedBy = topRowMovedBy,
        arrangement = Unit,
        rowsOnScreen = {
            rowsOnScreen()?.let { rows -> if (reordered()) rows.copy(keepsTopRow = false) else rows }
        },
        follow = { by, _ ->
            rowsOnScreen()?.takeIf { it.keepsTopRow }?.let { rows ->
                // The key first: core counts no moves while it keeps no row, as after a drag's first step.
                val top = listState.layoutInfo.visibleItemsInfo.first()
                val row = placeNow(top.key) ?: (rows.first.toInt() + by).coerceAtLeast(0)
                listState.requestScrollToItem(item(row), listState.firstVisibleItemScrollOffset)
            }
        },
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
    topRowMovedBy: () -> TopRowMovedBy?,
    rows: GridRows,
    isRow: (LazyGridItemInfo) -> Boolean,
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    // The places the grid composed last, which the reads of its layout take without observing them.
    val composed = remember(gridState) { Ref<GridRows>().apply { value = rows } }
    SideEffect { composed.value = rows }
    FollowRows(
        state = gridState,
        topRowMovedBy = topRowMovedBy,
        arrangement = rows,
        rowsOnScreen = {
            val places = checkNotNull(composed.value)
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
        follow = { by, drawn ->
            // The layout is still the one before the change. A heading can be the first item, so the kept row's own
            // offset places it, and a layout that shows headings alone has no line to keep.
            val kept = gridState.layoutInfo.visibleItemsInfo.firstOrNull(isRow)
            // At its top the grid keeps no row and stays there.
            if (kept != null && gridState.canScrollBackward) {
                val position = (drawn.position(kept.index) + by).coerceAtLeast(0)
                gridState.requestScrollToItem(rows.item(position), -kept.offset.y)
            }
        },
        report = report,
    )
}

/**
 * Reports what [rowsOnScreen] reads from the layout of [state] as it changes, with the [topRowMovedBy] of the value
 * that layout draws, and runs [follow] in the frame that first draws a value whose kept row moved, or a new
 * [arrangement] of the items. [follow] takes how many rows further down the kept row moved, 0 when only the
 * arrangement changed, and the arrangement the layout has until then.
 */
@Composable
private fun <Arrangement> FollowRows(
    state: ScrollableState,
    topRowMovedBy: () -> TopRowMovedBy?,
    arrangement: Arrangement,
    rowsOnScreen: () -> BridgeRowsOnScreen?,
    follow: (by: Int, drawn: Arrangement) -> Unit,
    report: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
) {
    val current = topRowMovedBy()
    val drawn = remember(state) { Ref<Pair<TopRowMovedBy?, Arrangement>>().apply { value = current to arrangement } }
    LaunchedEffect(state, report) {
        // Of the list's values, only the layout is read, so that no report names the rows of one delivery at the places
        // of another. The layout is that of the value [drawn] names.
        snapshotFlow { rowsOnScreen()?.let { rows -> rows to checkNotNull(drawn.value).first } }
            .filterNotNull()
            .distinctUntilChanged()
            .collect { (rows, value) -> report(rows, value) }
    }
    // Before the frame's measure, so no frame draws the delivery's rows where the kept row was.
    SideEffect {
        val (drawnMovedBy, drawnArrangement) = checkNotNull(drawn.value)
        val by = current?.since(drawnMovedBy) ?: 0
        drawn.value = current to arrangement
        if (by != 0 || drawnArrangement != arrangement) {
            // Unobserved, so that no scroll runs this again.
            Snapshot.withoutReadObservation { follow(by, drawnArrangement) }
        }
    }
}
