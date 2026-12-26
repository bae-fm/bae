package fm.bae.app.ui

import androidx.compose.runtime.Stable
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.layout

/**
 * Has a lazy list or grid keep its place as rows come or go above, however it comes to lay out the new rows. The list
 * takes [modifier] and reads its rows and their count as it lays out. [FollowRowsOnScreen] and [StayAtTop] say what
 * place it keeps.
 */
@Stable
class RowsFollowed {
    /** Moves the list to its kept row from inside the scroll in progress. */
    internal var followBeforeScroll: () -> Unit = {}

    /** Moves the list to its kept row in the layout that starts. */
    internal var followBeforeLayout: () -> Unit = {}

    /** Moves the list to its top in the layout that starts, if it stays there. */
    internal var stayAtTopBeforeLayout: () -> Unit = {}

    val modifier: Modifier =
        Modifier
            .nestedScroll(
                object : NestedScrollConnection {
                    override fun onPreScroll(
                        available: Offset,
                        source: NestedScrollSource,
                    ): Offset {
                        followBeforeScroll()
                        return Offset.Zero
                    }
                },
            ).layout { list, constraints ->
                // Unobserved, so that only what the list reads lays it out again.
                Snapshot.withoutReadObservation {
                    stayAtTopBeforeLayout()
                    followBeforeLayout()
                }
                val placeable = list.measure(constraints)
                layout(placeable.width, placeable.height) { placeable.place(0, 0) }
            }
}
