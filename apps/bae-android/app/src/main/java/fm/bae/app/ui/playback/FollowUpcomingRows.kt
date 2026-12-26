package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowRowsOnScreen
import uniffi.bae_bridge_playback.BridgeQueueLane

/**
 * Tells the tail which of its rows show in [listState], and keeps the top one where it is while an upcoming track is
 * the first item on screen. The items above the upcoming tracks are those [queueContent] adds before them.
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
        topRowMove = { queue.order.context.topRowMove },
        position = { item -> (item.key as? String)?.let(queue::upcomingIndex) },
        item = { index -> itemsAboveUpcoming(queue, hasNowPlaying) + index },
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

/** How many items [queueContent] adds above the upcoming tracks, with the now playing item when [hasNowPlaying]. */
private fun itemsAboveUpcoming(
    queue: ReorderableQueue,
    hasNowPlaying: Boolean,
): Int {
    val nowPlaying = if (hasNowPlaying) 1 else 0
    val commandFailure = if (queue.failures.command != null) 1 else 0
    val upNext = if (queue.value.upNextCount > 0u) 1 + queue.order.manual.size else 0
    val contextHeader = 1
    return nowPlaying + commandFailure + upNext + contextHeader
}

/** The start of the key of an upcoming track's item while its row is not read, before its index in the tail. */
internal const val PLACEHOLDER_KEY = "placeholder-"
