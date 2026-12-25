package fm.bae.app.ui

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.node.Ref

/**
 * Keeps [listState] at its top when the list comes to start with another row. A lazy list follows its first visible
 * row by key, which keeps the rows in place further down, and at the top would leave a row that arrives above the
 * first one off screen. [firstKey] gives a value that differs when such a row arrives, such as the first row's key.
 */
@Composable
fun StayAtTop(
    listState: LazyListState,
    firstKey: () -> Any?,
) {
    val key = firstKey()
    val last = remember(listState) { Ref<Any?>().apply { value = key } }
    // Before the frame's measure, so no frame draws the list with the new row off screen.
    SideEffect {
        if (last.value != key) {
            last.value = key
            // Unobserved, so that no scroll runs the list again.
            val atTop =
                Snapshot.withoutReadObservation {
                    listState.firstVisibleItemIndex == 0 && listState.firstVisibleItemScrollOffset == 0
                }
            if (atTop) listState.requestScrollToItem(0)
        }
    }
}
