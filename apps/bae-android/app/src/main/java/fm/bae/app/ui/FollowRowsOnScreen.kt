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
import fm.bae.app.data.ListViewDelivery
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
        topRowMove = { page.topRowMove },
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
 * shows. For each delivery of [topRowMove], which says where the kept row is now, the list scrolls to that row's item,
 * at the offset it has, in the frame that first draws the delivery.
 */
@Composable
fun FollowRowsOnScreen(
    listState: LazyListState,
    topRowMove: () -> ListViewDelivery<*>?,
    position: (LazyListItemInfo) -> Int?,
    item: (Int) -> Int,
    staysAtTop: Boolean = false,
    report: (BridgeRowsOnScreen) -> Unit,
) {
    LaunchedEffect(listState, report) {
        // Only the layout is read, so that no report names the rows of one delivery at the places of another.
        snapshotFlow {
            val items = listState.layoutInfo.visibleItemsInfo
            val rows = items.mapNotNull(position)
            if (rows.isEmpty()) {
                null
            } else {
                BridgeRowsOnScreen(
                    first = rows.first().toULong(),
                    last = rows.last().toULong(),
                    keepsTopRow = position(items.first()) != null && !(staysAtTop && !listState.canScrollBackward),
                )
            }
        }.filterNotNull()
            .distinctUntilChanged()
            .collect { report(it) }
    }
    val current = topRowMove()
    val drawn = remember(listState) { Ref<ListViewDelivery<*>>().apply { value = current } }
    // Before the frame's measure, so no frame draws the delivery's rows where the kept row was.
    SideEffect {
        if (drawn.value !== current) {
            drawn.value = current
            current?.topRowMovedTo?.let { moved ->
                // Unobserved, so that no scroll runs this again.
                Snapshot.withoutReadObservation {
                    listState.requestScrollToItem(item(moved), listState.firstVisibleItemScrollOffset)
                }
            }
        }
    }
}
