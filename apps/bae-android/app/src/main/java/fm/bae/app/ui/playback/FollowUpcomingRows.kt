package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowRowsOnScreen
import fm.bae.app.ui.HeldRow
import fm.bae.app.ui.RowsFollowed

/**
 * Tells the tail which of its rows show in [listState], at their places in core's read, and keeps the top one where it
 * is while an upcoming track is the first item on screen. From a drag's first step until the lane shows core's read
 * again, the row it tells the tail to keep is the lane's kept one ([ContextLaneOrder.keptRow]), wherever the person
 * scrolls. [aboveUpcoming] adds the list's items above the upcoming tracks. The list takes the modifier of
 * [followed].
 */
@Composable
internal fun FollowUpcomingRows(
    session: OpenLibrary,
    queue: ReorderableQueue,
    listState: LazyListState,
    followed: RowsFollowed,
    aboveUpcoming: LazyListScope.() -> Boolean,
) {
    val item = { index: Int -> ItemCount().apply { aboveUpcoming() }.count + index }
    FollowRowsOnScreen(
        listState = listState,
        followed = followed,
        topRowMovedBy = { queue.order.context.topRowMovedBy },
        position = { drawn -> queue.order.upcomingRow(drawn.key) },
        item = item,
        held = {
            queue.order.context.keptRow
                ?.let { kept -> HeldRow(position = kept.index, item = item(kept.position)) }
        },
        movesTakenOff = { queue.order.context.movesTakenOff },
        report = session.playback.upcoming::show,
    )
}

/**
 * Where core's read has the first upcoming track on screen in [listState]. Asked at a step of a drag onto such a
 * track, so the screen shows one.
 */
internal fun QueueOrder.topUpcomingRow(listState: LazyListState): Int =
    listState.layoutInfo.visibleItemsInfo.firstNotNullOf { upcomingRow(it.key) }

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

/** Where core's read has the upcoming track of the item keyed [key]; null for any other item. */
private fun QueueOrder.upcomingRow(key: Any): Int? =
    when {
        key !is String -> {
            null
        }

        // Only the tail has rows that are not read, so only its items have these keys.
        key.startsWith(PLACEHOLDER_KEY) -> {
            key.removePrefix(PLACEHOLDER_KEY).toInt()
        }

        else -> {
            coreIndexOf(key)
        }
    }

/** The key of an upcoming track's item while its row is not read, which says where core's read has it. */
internal fun placeholderKey(coreIndex: Int): String = PLACEHOLDER_KEY + coreIndex

/** The start of the key of an upcoming track's item while its row is not read. */
private const val PLACEHOLDER_KEY = "placeholder-"
