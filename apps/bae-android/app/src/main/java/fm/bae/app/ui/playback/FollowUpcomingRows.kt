package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowRowsOnScreen
import fm.bae.app.ui.RowsFollowed

/**
 * Tells the tail which of its rows show in [listState], at their places in core's read, and keeps the first one that no
 * drag moved where it is while an upcoming track is the first item on screen. [aboveUpcoming] adds the list's items
 * above the upcoming tracks. The list takes the modifier of [followed].
 */
@Composable
internal fun FollowUpcomingRows(
    session: OpenLibrary,
    queue: ReorderableQueue,
    listState: LazyListState,
    followed: RowsFollowed,
    aboveUpcoming: LazyListScope.() -> Boolean,
) {
    FollowRowsOnScreen(
        listState = listState,
        followed = followed,
        topRowMovedBy = { queue.order.context.topRowMovedBy },
        position = { item -> queue.upcomingRow(item.key)?.index },
        item = { index -> ItemCount().apply { aboveUpcoming() }.count + index },
        moved = { item -> queue.upcomingRow(item.key)?.movedByDrag == true },
        movesTakenOff = { queue.order.context.movesTakenOff },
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

/** Where core's read has the upcoming track of the item keyed [key]; null for any other item. */
private fun ReorderableQueue.upcomingRow(key: Any): CoreRow? =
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
            order.coreRowOf(key)
        }
    }

/** The key of an upcoming track's item while its row is not read, which says where core's read has it. */
internal fun placeholderKey(row: CoreRow): String =
    PLACEHOLDER_KEY + (if (row.movedByDrag) MOVED_KEY else "") + row.index

/** The start of the key of an upcoming track's item while its row is not read. */
private const val PLACEHOLDER_KEY = "placeholder-"

/** What follows [PLACEHOLDER_KEY] in the key of a row that a drag moved. */
private const val MOVED_KEY = "moved-"
