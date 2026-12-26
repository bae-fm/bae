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
 * Tells the tail which of its rows show in [listState], at their places in core's read, and keeps the first one that no
 * drag moved where it is while an upcoming track is the first item on screen. From a drop until the lane shows core's
 * read again, the row it tells the tail to keep is the lane's kept one ([ContextLaneOrder.keptRow]), wherever the
 * person scrolls. [aboveUpcoming] adds the list's items above the upcoming tracks. The list takes the
 * modifier of [followed].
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
        position = { drawn -> queue.order.upcomingRow(drawn.key)?.index },
        item = item,
        moved = { drawn -> queue.order.upcomingRow(drawn.key)?.movedByDrag == true },
        held = {
            queue.order.context.keptRow
                ?.let { kept -> HeldRow(position = kept.index, item = item(kept.position)) }
        },
        movesTakenOff = { queue.order.context.movesTakenOff },
        report = session.playback.upcoming::show,
    )
}

/**
 * The position in what's playing from of the first of its rows on screen in [listState]; null while the screen shows
 * none.
 */
internal fun QueueOrder.topUpcomingPosition(listState: LazyListState): Int? =
    listState.layoutInfo.visibleItemsInfo
        .firstNotNullOfOrNull { upcomingRow(it.key) }
        ?.let { context.positionOf(it.index) }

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
private fun QueueOrder.upcomingRow(key: Any): CoreRow? =
    when {
        key !is String -> {
            null
        }

        // Only the tail has rows that are not read, so only its items have these keys.
        key.startsWith(PLACEHOLDER_KEY) -> {
            val row = key.removePrefix(PLACEHOLDER_KEY)
            CoreRow(row.removePrefix(MOVED_KEY).toInt(), movedByDrag = row.startsWith(MOVED_KEY))
        }

        else -> {
            coreRowOf(key)
        }
    }

/** The key of an upcoming track's item while its row is not read, which says where core's read has it. */
internal fun placeholderKey(row: CoreRow): String =
    PLACEHOLDER_KEY + (if (row.movedByDrag) MOVED_KEY else "") + row.index

/** The start of the key of an upcoming track's item while its row is not read. */
private const val PLACEHOLDER_KEY = "placeholder-"

/** What follows [PLACEHOLDER_KEY] in the key of a row that a drag moved. */
private const val MOVED_KEY = "moved-"
