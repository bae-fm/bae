package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowRowsOnScreen
import uniffi.bae_bridge_playback.BridgeQueueLane

/**
 * Tells the tail which of its rows show in [listState], and keeps the top one where it is while an upcoming track is
 * the first item on screen and no drag's moves show over core's order. [aboveUpcoming] adds the list's items above
 * the upcoming tracks.
 */
@Composable
internal fun FollowUpcomingRows(
    session: OpenLibrary,
    queue: ReorderableQueue,
    listState: LazyListState,
    aboveUpcoming: LazyListScope.() -> Boolean,
) {
    FollowRowsOnScreen(
        listState = listState,
        topRowMovedBy = { queue.order.context.topRowMovedBy },
        position = { item -> (item.key as? String)?.let(queue::upcomingIndex) },
        item = { index -> ItemCount().apply { aboveUpcoming() }.count + index },
        reordered = { queue.order.context.hasMoves },
        placeNow = { key -> (key as? String)?.let(queue.order.context::indexOfEntry) },
        report = session.playback.upcoming::show,
    )
}

/** A list's scope that counts the items it is given and composes none. */
private class ItemCount : LazyListScope {
    var count = 0
        private set

    override fun item(
        key: Any?,
        contentType: Any?,
        content: @Composable LazyItemScope.() -> Unit,
    ) {
        count++
    }

    override fun items(
        count: Int,
        key: ((index: Int) -> Any)?,
        contentType: (index: Int) -> Any?,
        itemContent: @Composable LazyItemScope.(index: Int) -> Unit,
    ) {
        this.count += count
    }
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
