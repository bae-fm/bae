package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowRowsOnScreen
import uniffi.bae_bridge_playback.BridgeQueueLane

/**
 * Tells the tail which of its rows show in [listState], and keeps the top one where it is while an upcoming track is
 * the first item on screen and no drag's moves show over core's order.
 */
@Composable
internal fun FollowUpcomingRows(
    session: OpenLibrary,
    queue: ReorderableQueue,
    listState: LazyListState,
    hasNowPlaying: Boolean,
) {
    FollowRowsOnScreen(
        listState = listState,
        topRowMovedBy = { queue.order.context.topRowMovedBy },
        position = { item -> (item.key as? String)?.let(queue::upcomingIndex) },
        item = { index -> queue.itemsAboveUpcoming(hasNowPlaying) + index },
        reordered = { queue.order.context.hasMoves },
        report = session.playback.upcoming::show,
    )
}

/** The index in the tail of the upcoming track's item keyed [key]; null for any other item. */
private fun ReorderableQueue.upcomingIndex(key: String): Int? =
    if (key.startsWith(PLACEHOLDER_KEY)) {
        // Only the tail has rows that are not read, so only its items have these keys.
        key.removePrefix(PLACEHOLDER_KEY).toInt()
    } else {
        order.placeOf(key)?.takeIf { it.lane == BridgeQueueLane.CONTEXT }?.position
    }

/** The start of the key of an upcoming track's item while its row is not read, before its index in the tail. */
internal const val PLACEHOLDER_KEY = "placeholder-"
