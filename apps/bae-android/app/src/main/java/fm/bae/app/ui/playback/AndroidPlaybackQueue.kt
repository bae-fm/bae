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
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.StayAtTop
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.TrackListing
import fm.bae.app.ui.components.TrackMark
import fm.bae.app.ui.components.TrackRowData
import fm.bae.app.ui.components.trackLine
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.tracks.nowPlayingMenu
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import sh.calvin.reorderable.ReorderableLazyListState
import sh.calvin.reorderable.rememberReorderableLazyListState
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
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
    val track = rememberTrackActions(session, afterOpening = onDismiss)
    val sheet = QueueSheet(session, queue, track, onSkipped = onDismiss)
    val aboveUpcoming: LazyListScope.() -> Boolean = {
        itemsAboveUpcoming(sheet, hasNowPlaying = nowPlaying != null) {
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
        }
    }
    val followed = remember { RowsFollowed() }
    FollowUpcomingRows(session, queue, listState, followed, aboveUpcoming)

    // The keys of the rows that can arrive above the others, the one highest in the list first.
    StayAtTop(listState, followed) {
        when {
            nowPlaying != null -> "nowplaying"
            queue.failures.command != null -> "command-failure"
            queue.value.upNextCount > 0u -> "uphdr"
            else -> null
        }
    }
    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxWidth().then(followed.modifier).countsLayout("AndroidPlaybackQueue"),
    ) {
        queueContent(sheet, aboveUpcoming)
    }
}

/** What the drag handle of a queue row calls. */
internal class QueueDragHandle(
    /** The person lifted a row to drag it. */
    val onLifted: (entryId: String, place: RowPlace) -> Unit,
    /** A drag ended: sends core the one reorder its steps made. */
    val onDropped: () -> Unit,
)

/**
 * The queue as a sheet shows it: its optimistic order, the drag state that reorders it, and the
 * failures of the commands the sheet sends.
 */
internal class ReorderableQueue(
    val order: QueueOrder,
    val reorderState: ReorderableLazyListState,
    val dragHandle: QueueDragHandle,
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
    val failures = rememberQueueFailures()
    val order = remember { QueueOrder(failures::bug) }
    val scope = rememberCoroutineScope()
    val reorderState =
        rememberReorderableLazyListState(listState) { from, to ->
            // A step of the drag moves the rows on screen only; its release sends the one reorder.
            val onto = to.key as? String
            if (onto == null || order.step(onto) == null) {
                logger.debug("reorder: nothing moved (from=${from.key}, to=${to.key})")
            }
        }
    val onLifted: (String, RowPlace) -> Unit = { entryId, place ->
        order.lifted(entryId, place) { order.topUpcomingRow(listState) }
    }
    // QueueOrder keeps the dragged order over its lane until the reorder returns; then the lane shows core's
    // read of the order the queue's tables hold, whether the reorder moved the row, moved nothing or failed
    // (and the sheet shows its error).
    val onDropped: () -> Unit = {
        order.released()?.let { drop ->
            scope.launch {
                failures.answer(
                    "reorderEntry",
                    about = "${drop.entryId} below ${drop.above} above ${drop.below}",
                ) {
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

    LaunchedEffect(order, queueState) {
        snapshotFlow { queueState.value }.collect { queue -> order.apply(queue.manual, queue.context) }
    }
    // One object for as long as the sheet shows, which reads the queue's values where it draws them, so a change of
    // them runs only what draws them and no row captures a new one.
    val dragHandle = remember(onLifted, onDropped) { QueueDragHandle(onLifted, onDropped) }
    return remember(order, reorderState, dragHandle, failures) {
        ReorderableQueue(order, reorderState, dragHandle, failures, readFailure, queueState)
    }
}

/** The sheet that lists the queue, as its items need it. [onSkipped] runs after a tap-to-skip. */
internal class QueueSheet(
    val session: OpenLibrary,
    val queue: ReorderableQueue,
    val track: TrackActions,
    val onSkipped: (() -> Unit)?,
)

// The queue as a sheet lists it: [aboveUpcoming], which the sheet makes with [itemsAboveUpcoming], then the upcoming
// tracks where it says they follow, and a stopped read of them with Retry.
internal fun LazyListScope.queueContent(
    sheet: QueueSheet,
    aboveUpcoming: LazyListScope.() -> Boolean,
) {
    if (!aboveUpcoming()) return
    val order = sheet.queue.order
    // The context tail can be as long as the library, and core reads only part of it: the screen reports the rows
    // it shows, core keeps a window around them, and a row core has not read shows a placeholder.
    queueRows(sheet, QueueLane(BridgeQueueLane.CONTEXT, size = order.context.size, itemAt = order.context::itemAt))
    item(key = "upcoming-failure") { UpcomingFailureNotice(sheet.session) }
}

/**
 * Adds the items above the upcoming tracks: the sheet's [own] item, a failed queue command, Up next and the
 * context's label, with what takes the lanes' place where they don't show. Returns whether the upcoming tracks follow.
 */
internal fun LazyListScope.itemsAboveUpcoming(
    sheet: QueueSheet,
    hasNowPlaying: Boolean,
    own: LazyListScope.() -> Unit,
): Boolean {
    val queue = sheet.queue
    own()
    // No item while no command has failed: a list counts a first item of no height as scrolled past, so at its top
    // it would follow the item below, and leave a row that arrives above that one off screen.
    queue.failures.command?.let { failure ->
        item(key = "command-failure") { QueueCommandFailure(failure, onDismiss = queue.failures::dismiss) }
    }
    val lanesShow = lanesShowOrWhyNot(queue, hasNowPlaying)
    if (lanesShow && queue.listsUpNext) {
        item(key = "uphdr") { UpNextSectionLabel(sheet.session, queue.failures) }
        // Core reads Up Next whole, so each of its rows is read.
        val manual = queue.order.manual
        queueRows(sheet, QueueLane(BridgeQueueLane.MANUAL, size = manual.size, itemAt = manual::get))
    }
    val upcomingFollow = lanesShow && queue.order.context.size > 0
    if (upcomingFollow) contextLabel(sheet)
    return upcomingFollow
}

// Whether the queue's lanes show. Where they don't, adds the failure of its last read or that nothing follows, and
// nothing before the first queue status.
private fun LazyListScope.lanesShowOrWhyNot(
    queue: ReorderableQueue,
    hasNowPlaying: Boolean,
): Boolean {
    val failure = queue.readFailure
    if (failure != null) {
        item(key = "read-failure") {
            AndroidNotice(
                error = failure,
                modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.page),
                look = NoticeLook.QUIET,
            )
        }
        return false
    }
    // Only show the empty message when nothing follows at all; with a context
    // present, the "Playing from" section below carries the queue.
    val isEmpty = queue.value.isEmpty
    if (isEmpty == true) {
        item(key = "empty") {
            Text(
                text = stringResource(if (hasNowPlaying) R.string.queue_nothing_up_next else R.string.queue_empty),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.fillMaxWidth().padding(ThemeSpace.page),
            )
        }
    }
    // Before the first queue status, whether anything follows is not known.
    return isEmpty == false
}

// The label of what's playing from.
private fun LazyListScope.contextLabel(sheet: QueueSheet) {
    val queue = sheet.queue
    item(key = "ctxhdr") {
        val labelRes =
            when (queue.order.context.kind) {
                BridgePlaybackSourceKind.LIBRARY -> R.string.queue_section_your_library
                BridgePlaybackSourceKind.TRACKS -> R.string.queue_section_these_tracks
                BridgePlaybackSourceKind.RELEASE, null -> R.string.queue_section_playing_from
            }
        ContextSectionLabel(
            session = sheet.session,
            failures = queue.failures,
            text = stringResource(labelRes),
            shuffled = queue.value.shuffled,
        )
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
                failures.answer(
                    "setShuffle",
                    about = "${!shuffled}",
                ) { session.appHandle.playbackArea.setShuffle(!shuffled) }
            }
        },
        modifier = Modifier.countsLayout("ContextSectionLabel"),
    )
}
