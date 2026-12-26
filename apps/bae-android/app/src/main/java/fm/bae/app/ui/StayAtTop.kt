package fm.bae.app.ui

import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.node.Ref

/**
 * Keeps [listState] at its top when the list comes to start with another row. A lazy list follows its first visible
 * row by key, which keeps the rows in place further down, and at the top would leave a row that arrives above the
 * first one off screen. [firstKey] gives a value that differs when such a row arrives, such as the first row's key.
 * The list takes the modifier of [followed].
 */
@Composable
fun StayAtTop(
    listState: LazyListState,
    followed: RowsFollowed,
    firstKey: () -> Any?,
) {
    StayAtTop(
        followed = followed,
        state = listState,
        atTop = { listState.firstVisibleItemIndex == 0 && listState.firstVisibleItemScrollOffset == 0 },
        scrollToTop = { listState.requestScrollToItem(0) },
        firstKey = firstKey,
    )
}

/** [StayAtTop] for a lazy grid, which follows its first visible item by key as a lazy list does. */
@Composable
fun StayAtTop(
    gridState: LazyGridState,
    followed: RowsFollowed,
    firstKey: () -> Any?,
) {
    StayAtTop(
        followed = followed,
        state = gridState,
        atTop = { gridState.firstVisibleItemIndex == 0 && gridState.firstVisibleItemScrollOffset == 0 },
        scrollToTop = { gridState.requestScrollToItem(0) },
        firstKey = firstKey,
    )
}

@Composable
private fun StayAtTop(
    followed: RowsFollowed,
    state: ScrollableState,
    atTop: () -> Boolean,
    scrollToTop: () -> Unit,
    firstKey: () -> Any?,
) {
    val key = firstKey()
    val last = remember(state) { Ref<Any?>().apply { value = key } }

    fun stay(key: Any?) {
        if (last.value != key) {
            last.value = key
            if (atTop()) scrollToTop()
        }
    }
    // Before the frame's measure, so no frame draws the list with the new row off screen.
    SideEffect {
        // Unobserved, so that no scroll runs the list again.
        Snapshot.withoutReadObservation { stay(key) }
        followed.stayAtTopBeforeLayout = { stay(firstKey()) }
    }
}
