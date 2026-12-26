package fm.bae.app.ui.playback

import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.R
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.components.listedTrackRow
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import sh.calvin.reorderable.ReorderableCollectionItemScope
import sh.calvin.reorderable.ReorderableItem
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueLane

/** One lane's rows for [queueRows], one row per index. */
internal class QueueLane(
    val lane: BridgeQueueLane,
    val size: Int,
    val itemAt: (Int) -> BridgeQueueEntry?,
)

// One lane's reorderable rows, keyed by entry id; a row shows a placeholder until core reads the row at that index,
// and its key says where core's read has it.
internal fun LazyListScope.queueRows(
    sheet: QueueSheet,
    lane: QueueLane,
) {
    val queue = sheet.queue
    val laneKind = lane.lane
    // Up Next is read whole, so each row with no entry is one of what's playing from.
    val key = { index: Int -> lane.itemAt(index)?.entryId ?: placeholderKey(queue.order.context.coreIndexAt(index)) }
    items(count = lane.size, key = key) { index ->
        val item = lane.itemAt(index)
        if (item == null) {
            AndroidQueuePlaceholderRow()
        } else {
            val row = queue.order.rowAt(RowPlace(laneKind, index))
            DisposableEffect(item.entryId, row) {
                queue.order.placed(item.entryId, row)
                onDispose { queue.order.unplaced(item.entryId) }
            }
            ReorderableItem(queue.reorderState, key = item.entryId) { isDragging ->
                QueueEntryRow(
                    sheet.session,
                    queue,
                    item,
                    sheet.track,
                    isDragging,
                    sheet.onSkipped,
                )
            }
        }
    }
}

/** One queue entry's row: its track, Play and Remove from queue in its menu, and the handle that drags it. */
@Composable
private fun ReorderableCollectionItemScope.QueueEntryRow(
    session: OpenLibrary,
    queue: ReorderableQueue,
    item: BridgeQueueEntry,
    track: TrackActions,
    isDragging: Boolean,
    onSkipped: (() -> Unit)?,
) {
    val failures = queue.failures
    val scope = rememberCoroutineScope()
    // The list gives each run of this item a new scope, so the row takes the modifier the scope makes, which the
    // item keeps for the entry, and the row skips when its own values are the same. The handle's gesture keeps the
    // callbacks it started with, so they take nothing that changes as the rows shift.
    val entryId = item.entryId
    val handle =
        remember(entryId, queue) {
            Modifier.longPressDraggableHandle(
                onDragStarted = { queue.dragHandle.onLifted(entryId) },
                onDragStopped = queue.dragHandle.onDropped,
            )
        }
    val skip: () -> Unit = {
        scope.launch {
            failures
                .answer("skipToEntry", about = "${item.entryId}") {
                    session.appHandle.playbackArea.skipToEntry(item.entryId)
                }?.let { onSkipped?.invoke() }
        }
    }
    AndroidTrackRow(
        // A queued entry is not the playing one, which the queue's own row of the track playing shows.
        data = LocalContext.current.listedTrackRow(item.track, current = null),
        menu =
            track.menu(
                track = item.track,
                onPlay = skip,
                removal =
                    TrackRemoval(R.string.track_menu_remove_from_queue) {
                        scope.launch {
                            failures.answer("removeEntry", about = "${item.entryId}") {
                                session.appHandle.playbackArea.removeEntry(item.entryId)
                            }
                        }
                    },
            ),
        onClick = skip,
        dragging = isDragging,
        drag = handle,
        modifier = Modifier.countsLayout("QueueEntryRow"),
    )
}
