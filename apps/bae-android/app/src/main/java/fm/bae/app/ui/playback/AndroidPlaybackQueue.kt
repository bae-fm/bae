package fm.bae.app.ui.playback

import android.content.Context
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.durationClockLabel
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.QueueProjection
import fm.bae.app.playback.library
import fm.bae.app.playback.title
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.StayAtTop
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.TrackListing
import fm.bae.app.ui.components.TrackMark
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.components.TrackRowData
import fm.bae.app.ui.components.listedTrackRow
import fm.bae.app.ui.components.trackLine
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.tracks.nowPlayingMenu
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import sh.calvin.reorderable.ReorderableCollectionItemScope
import sh.calvin.reorderable.ReorderableItem
import sh.calvin.reorderable.ReorderableLazyListState
import sh.calvin.reorderable.rememberReorderableLazyListState
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueLane
import uniffi.bae_bridge_playback.bridgeQueueGap
import uniffi.bae_bridge_shared.bridgeClock

private const val TAG = "bae.AndroidPlaybackQueue"
private val logger = BaeLogger(TAG)

/** The play queue for a sheet that names it: the playing track, then the drag-reorderable lanes. */
@Composable
fun AndroidPlaybackQueue(
    session: OpenLibrary,
    onDismiss: () -> Unit,
) {
    val nowPlaying by session.playback.nowPlaying.collectAsState()
    val listState = rememberLazyListState()
    val queue = rememberReorderableQueue(session, listState)
    FollowUpcomingRows(session, queue, listState, hasNowPlaying = nowPlaying != null)
    val track = rememberTrackActions(session, afterOpening = onDismiss)

    // The keys of the rows that can arrive above the others, the one highest in the list first.
    StayAtTop(listState) {
        when {
            nowPlaying != null -> "nowplaying"
            queue.failures.command != null -> "command-failure"
            queue.value.upNextCount > 0u -> "uphdr"
            else -> null
        }
    }
    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxWidth().countsLayout("AndroidPlaybackQueue"),
    ) {
        nowPlaying?.let { np ->
            item(key = "nowplaying") {
                AndroidEyebrow(
                    text = stringResource(R.string.queue_section_now_playing),
                    spaceAbove = 0.dp,
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .padding(
                                start = ThemeSpace.edge,
                                top = ThemeSpace.related,
                                end = ThemeSpace.edge,
                                bottom = ThemeSpace.inline,
                            ),
                )
                val context = LocalContext.current
                AndroidTrackRow(data = context.nowPlayingRow(np), menu = track.nowPlayingMenu(np))
            }
        }
        queueContent(
            session = session,
            queue = queue,
            track = track,
            hasNowPlaying = nowPlaying != null,
            onSkipped = onDismiss,
        )
    }
}

/**
 * The queue as a sheet shows it: its optimistic order, the drag state that reorders it, and the
 * failures of the commands the sheet sends.
 */
internal class ReorderableQueue(
    val order: QueueOrder,
    val reorderState: ReorderableLazyListState,
    /** A drag ended: sends core the one reorder its steps made. */
    val onDropped: () -> Unit,
    val failures: QueueFailures,
    private val readFailureState: State<DisplayError?>,
    private val valueState: State<QueueProjection>,
) {
    /** The queue's last read failed, so its order is no longer known to be current; shown in its place. */
    val readFailure: DisplayError? get() = readFailureState.value

    /**
     * Core's queue value: its shuffle mode, which the context section's toggle shows, its count of Up Next
     * and whether nothing is to play after the playing track.
     */
    val value: QueueProjection get() = valueState.value

    /** Whether the queue lists Up Next, above what's playing from. */
    val listsUpNext: Boolean get() = value.upNextCount > 0u

    /**
     * How many items are above the upcoming tracks while the list shows them: those [queueContent] adds before them,
     * and the sheet's own item above the queue when [hasNowPlaying].
     */
    fun itemsAboveUpcoming(hasNowPlaying: Boolean): Int {
        val nowPlaying = if (hasNowPlaying) 1 else 0
        val commandFailure = if (failures.command != null) 1 else 0
        val upNext = if (listsUpNext) 1 + order.manual.size else 0
        val contextLabel = 1
        return nowPlaying + commandFailure + upNext + contextLabel
    }
}

/** The optimistic queue order and its reorderable list state, re-seeded from core except during a drag. */
@Composable
internal fun rememberReorderableQueue(
    session: OpenLibrary,
    listState: LazyListState,
): ReorderableQueue {
    val queueState = session.playback.queue.collectAsState()
    val readFailure =
        session.playback.readFailures.queue
            .collectAsState()
    val order = remember { QueueOrder() }
    val failures = rememberQueueFailures()
    val scope = rememberCoroutineScope()
    val reorderState =
        rememberReorderableLazyListState(listState) { from, to ->
            // A step of the drag moves the rows on screen only; its release sends the one reorder.
            val onto = to.key as? String
            if (onto == null || order.step(onto) == null) {
                logger.debug("reorder: nothing moved (from=${from.key}, to=${to.key})")
            }
        }
    // QueueOrder keeps the dragged order over its lane until the reorder returns; then the lane shows core's
    // read of the order the queue's tables hold, whether the reorder moved the row, moved nothing or failed
    // (and the sheet shows its error).
    val onDropped: () -> Unit = {
        order.released()?.let { drop ->
            scope.launch {
                failures.answer("reorderEntry ${drop.entryId} below ${drop.above} above ${drop.below}") {
                    // A step of the drag goes onto a read row, which stays beside the dragged one.
                    val gap =
                        checkNotNull(bridgeQueueGap(drop.above, drop.below)) {
                            "the dragged row has no read row beside it"
                        }
                    session.appHandle.playbackArea.reorderEntry(drop.entryId, gap)
                }
                order.reorderReturned(drop.lane)
            }
        }
    }

    // The sheet reads the context's tail while it shows it.
    DisposableEffect(session) {
        val shown = session.playback.showUpcoming()
        onDispose { shown.close() }
    }

    // QueueOrder ignores new queue values during a drag, and replaces both lanes with core's latest rows when it ends.
    LaunchedEffect(order, reorderState, queueState) {
        snapshotFlow { reorderState.isAnyItemDragging to queueState.value }.collect { (dragging, queue) ->
            if (dragging) {
                order.dragging()
            } else {
                order.apply(queue.manual, queue.context)
            }
        }
    }
    // One object for as long as the sheet shows, which reads the queue's values where it draws them, so a change of
    // them runs only what draws them and no row captures a new one.
    return remember(order, reorderState, onDropped, failures) {
        ReorderableQueue(order, reorderState, onDropped, failures, readFailure, queueState)
    }
}

// The queue's lanes, an empty message, or the failure of its last read, below the caller's now-playing header, and
// nothing before the first queue status; `onSkipped` runs after a tap-to-skip.
// A failed queue command shows above the lanes, and a stopped read of the context tail below it, with Retry.
internal fun LazyListScope.queueContent(
    session: OpenLibrary,
    queue: ReorderableQueue,
    track: TrackActions,
    hasNowPlaying: Boolean,
    onSkipped: (() -> Unit)?,
) {
    // No item while no command has failed: a list counts a first item of no height as scrolled past, so at its top
    // it would follow the item below, and leave a row that arrives above that one off screen.
    queue.failures.command?.let { failure ->
        item(key = "command-failure") { QueueCommandFailure(failure, onDismiss = queue.failures::dismiss) }
    }
    queue.readFailure?.let { failure ->
        item(key = "read-failure") {
            AndroidNotice(
                error = failure,
                modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.page),
                look = NoticeLook.QUIET,
            )
        }
        return
    }
    // Only show the empty message when nothing follows at all; with a context
    // present, the "Playing from" section below carries the queue.
    when (queue.value.isEmpty) {
        // Before the first queue status, whether anything follows is not known.
        null -> {
            Unit
        }

        true -> {
            item(key = "empty") {
                Text(
                    text = stringResource(if (hasNowPlaying) R.string.queue_nothing_up_next else R.string.queue_empty),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.fillMaxWidth().padding(ThemeSpace.page),
                )
            }
        }

        false -> {
            queueLanes(session, queue, track, onSkipped)
        }
    }
}

// Up next and what's playing from.
private fun LazyListScope.queueLanes(
    session: OpenLibrary,
    queue: ReorderableQueue,
    track: TrackActions,
    onSkipped: (() -> Unit)?,
) {
    val order = queue.order
    if (queue.listsUpNext) {
        item(key = "uphdr") { UpNextSectionLabel(session, queue.failures) }
        // Core reads Up Next whole, so each of its rows is read.
        queueRows(
            session,
            QueueLane(BridgeQueueLane.MANUAL, size = order.manual.size, itemAt = order.manual::get),
            queue,
            track,
            onSkipped,
        )
    }

    if (order.context.size > 0) {
        contextLane(session, queue, track, onSkipped)
    }
}

// The context section: its label, its rows, and a stopped read of its tail with Retry.
private fun LazyListScope.contextLane(
    session: OpenLibrary,
    queue: ReorderableQueue,
    track: TrackActions,
    onSkipped: (() -> Unit)?,
) {
    val order = queue.order
    item(key = "ctxhdr") {
        val labelRes =
            when (order.context.kind) {
                BridgePlaybackSourceKind.LIBRARY -> R.string.queue_section_your_library
                BridgePlaybackSourceKind.TRACKS -> R.string.queue_section_these_tracks
                BridgePlaybackSourceKind.RELEASE, null -> R.string.queue_section_playing_from
            }
        ContextSectionLabel(
            session = session,
            failures = queue.failures,
            text = stringResource(labelRes),
            shuffled = queue.value.shuffled,
        )
    }
    // The context tail can be as long as the library, and core reads only part of it: the screen reports the rows
    // it shows, core keeps a window around them, and a row core has not read shows a placeholder.
    queueRows(
        session,
        QueueLane(BridgeQueueLane.CONTEXT, size = order.context.size, itemAt = order.context::itemAt),
        queue,
        track,
        onSkipped,
    )
    item(key = "upcoming-failure") { UpcomingFailureNotice(session) }
}

/** One lane's rows for [queueRows], one row per index. */
private class QueueLane(
    val lane: BridgeQueueLane,
    val size: Int,
    val itemAt: (Int) -> BridgeQueueEntry?,
)

// One lane's reorderable rows, keyed by entry id; a row shows a placeholder until core reads the row at that index.
private fun LazyListScope.queueRows(
    session: OpenLibrary,
    lane: QueueLane,
    queue: ReorderableQueue,
    track: TrackActions,
    onSkipped: (() -> Unit)?,
) {
    val laneKind = lane.lane
    items(count = lane.size, key = { index -> lane.itemAt(index)?.entryId ?: "$PLACEHOLDER_KEY$index" }) { index ->
        val item = lane.itemAt(index)
        if (item == null) {
            AndroidQueuePlaceholderRow()
        } else {
            DisposableEffect(item.entryId, index) {
                queue.order.placed(item.entryId, RowPlace(laneKind, index))
                onDispose { queue.order.unplaced(item.entryId) }
            }
            ReorderableItem(queue.reorderState, key = item.entryId) { isDragging ->
                QueueEntryRow(session, queue, RowPlace(laneKind, index), item, track, isDragging, onSkipped)
            }
        }
    }
}

/** The playing track's row: its cover, title, line and length, which is not known until core has prepared the track. */
private fun Context.nowPlayingRow(nowPlaying: NowPlaying): TrackRowData {
    val shown = nowPlaying.display.library
    return TrackRowData(
        title = nowPlaying.display.title(this),
        line = shown?.let(::trackLine),
        duration = bridgeClock(nowPlaying.durationMs)?.let(::durationClockLabel),
        mark = TrackMark.CURRENT,
        listing = TrackListing(shown?.coverImage),
    )
}

// The manual lane's label with its Clear.
@Composable
private fun UpNextSectionLabel(
    session: OpenLibrary,
    failures: QueueFailures,
) {
    val scope = rememberCoroutineScope()
    AndroidQueueSection(
        title = stringResource(R.string.queue_section_up_next),
        clearDescription = stringResource(R.string.queue_clear_up_next),
        onClear = { scope.launch { failures.answer("clearUpNext") { session.appHandle.playbackArea.clearUpNext() } } },
        modifier = Modifier.countsLayout("UpNextSectionLabel"),
    )
}

// The context section's label with its Clear and shuffle toggle; the playing track keeps playing through both.
@Composable
private fun ContextSectionLabel(
    session: OpenLibrary,
    failures: QueueFailures,
    text: String,
    shuffled: Boolean,
) {
    val scope = rememberCoroutineScope()
    AndroidQueueSection(
        title = text,
        clearDescription = stringResource(R.string.queue_clear_playing_from),
        onClear = {
            scope.launch {
                failures.answer("clearPlayingFrom") { session.appHandle.playbackArea.clearPlayingFrom() }
            }
        },
        shuffled = shuffled,
        onShuffle = {
            scope.launch {
                failures.answer("setShuffle ${!shuffled}") { session.appHandle.playbackArea.setShuffle(!shuffled) }
            }
        },
        modifier = Modifier.countsLayout("ContextSectionLabel"),
    )
}

/** One queue entry's row: its track, Play and Remove from queue in its menu, and the handle that drags it. */
@Composable
private fun ReorderableCollectionItemScope.QueueEntryRow(
    session: OpenLibrary,
    queue: ReorderableQueue,
    place: RowPlace,
    item: BridgeQueueEntry,
    track: TrackActions,
    isDragging: Boolean,
    onSkipped: (() -> Unit)?,
) {
    val failures = queue.failures
    val scope = rememberCoroutineScope()
    // The list gives each run of this item a new scope, so the row takes the modifier the scope makes, which the
    // item keeps for the row's place, and the row skips when its own values are the same.
    val entryId = item.entryId
    val handle =
        remember(entryId, place, queue) {
            Modifier.longPressDraggableHandle(
                onDragStarted = { queue.order.started(entryId, place) },
                onDragStopped = queue.onDropped,
            )
        }
    val skip: () -> Unit = {
        scope.launch {
            failures
                .answer("skipToEntry ${item.entryId}") {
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
                            failures.answer("removeEntry ${item.entryId}") {
                                session.appHandle.playbackArea.removeEntry(item.entryId)
                            }
                        }
                    },
            ),
        onClick = skip,
        dragging = isDragging,
        reorderable = true,
        modifier = handle.countsLayout("QueueEntryRow"),
    )
}
