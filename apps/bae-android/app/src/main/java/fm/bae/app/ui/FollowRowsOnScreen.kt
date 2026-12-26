package fm.bae.app.ui

import androidx.compose.foundation.lazy.LazyListItemInfo
import androidx.compose.foundation.lazy.LazyListState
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
    val current = topRowMovedBy()
    val drawn = remember(listState) { Ref<TopRowMovedBy>().apply { value = current } }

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
    LaunchedEffect(listState, report) {
        // Of the list's values, only the layout is read, so that no report names the rows of one delivery at the places
        // of another. The layout is that of the value [drawn] names.
        snapshotFlow {
            rowsOnScreen()?.let { rows ->
                (if (reordered()) rows.copy(keepsTopRow = false) else rows) to drawn.value
            }
        }.filterNotNull()
            .distinctUntilChanged()
            .collect { (rows, value) -> report(rows, value) }
    }
    // Before the frame's measure, so no frame draws the delivery's rows where the kept row was.
    SideEffect {
        val by = current?.since(drawn.value) ?: 0
        drawn.value = current
        if (by != 0) {
            // Unobserved, so that no scroll runs this again.
            Snapshot.withoutReadObservation {
                rowsOnScreen()?.takeIf { it.keepsTopRow }?.let { rows ->
                    // The key first: core counts no moves while it keeps no row, as after a drag's first step.
                    val top = listState.layoutInfo.visibleItemsInfo.first()
                    val row = placeNow(top.key) ?: (rows.first.toInt() + by).coerceAtLeast(0)
                    listState.requestScrollToItem(item(row), listState.firstVisibleItemScrollOffset)
                }
            }
        }
    }
}
