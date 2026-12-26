package fm.bae.app.ui.storage

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.countLabelsText
import fm.bae.app.data.DownloadPageStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.ListPageState
import fm.bae.app.data.LiveValue
import fm.bae.app.factSeparator
import fm.bae.app.queueWaitText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowPageRows
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_transfers.BridgeDownloadCounts
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.bridgePinSummaryParts

/**
 * The Pinning screen: each pin's progress, pause and retry for the queue, and cancel per item. It reads none of
 * core's answers itself: the bar, the pins-at-once picker, the body and the summary line each read what they show.
 */
@Composable
fun AndroidStoragePinningContainer(
    session: OpenLibrary,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val counts = session.downloadStore.state.collectAsState()
    val config = session.configStore.config.collectAsState()
    val context = LocalContext.current
    // A failed read leaves no queue known to be current, so nothing acts on one.
    val queue = remember(counts) { derivedStateOf { (counts.value as? LiveValue.Current)?.value } }
    val paused = remember(queue) { derivedStateOf { queue.value?.paused == true } }
    val hasDownloads = remember(queue) { derivedStateOf { queue.value?.hasEntries == true } }
    val hasFailures = remember(queue) { derivedStateOf { queue.value?.hasFailures == true } }
    val concurrency = remember(config) { derivedStateOf { config.value.maxConcurrentDownloads } }
    val concurrencyLimit = remember(config) { derivedStateOf { config.value.maxConcurrentTransfers } }
    val summary =
        remember(queue, context) { derivedStateOf { queue.value?.let { queueSummaryText(context, it) }.orEmpty() } }
    val page = session.browserPages.downloads
    val screenRows = rememberScreenRows()
    DisposableEffect(page) {
        page.screenRows = screenRows
        page.activate(Unit)
        onDispose(page::deactivate)
    }
    AndroidStoragePinning(
        paused = paused,
        hasDownloads = hasDownloads,
        hasFailures = hasFailures,
        concurrency = concurrency,
        concurrencyLimit = concurrencyLimit,
        onBack = onBack,
        onPauseToggle = {
            if (queue.value != null) {
                session.messages.perform("pause or resume downloads") {
                    session.appHandle.transfersArea.setDownloadsPaused(!paused.value)
                }
            }
        },
        onRetry = { session.messages.perform("retry downloads") { session.appHandle.transfersArea.retryDownloads() } },
        onSelectConcurrency = { option -> setDownloadConcurrency(session, option) },
        modifier = modifier.countsLayout("AndroidStoragePinningContainer"),
    ) {
        DownloadsBody(
            session = session,
            counts = counts,
            summary = summary,
            page = page,
        )
    }
}

/**
 * The Pinning screen's layout: its bar with Retry and Pause or Resume, how many pins fetch at once, then the
 * [body] under a divider, which fills the rest of the screen. Each state is read where it shows.
 */
@Composable
fun AndroidStoragePinning(
    paused: State<Boolean>,
    hasDownloads: State<Boolean>,
    hasFailures: State<Boolean>,
    concurrency: State<UInt>,
    concurrencyLimit: State<UInt>,
    onBack: () -> Unit,
    onPauseToggle: () -> Unit,
    onRetry: () -> Unit,
    onSelectConcurrency: (UInt) -> Unit,
    modifier: Modifier = Modifier,
    body: @Composable BoxScope.() -> Unit,
) {
    Column(modifier = modifier.fillMaxSize().countsLayout("AndroidStoragePinning")) {
        AndroidPinningBar(
            paused = paused,
            hasDownloads = hasDownloads,
            hasFailures = hasFailures,
            onBack = onBack,
            onPauseToggle = onPauseToggle,
            onRetry = onRetry,
        )
        AndroidPinsAtOnceContainer(value = concurrency, limit = concurrencyLimit, onSelect = onSelectConcurrency)
        AndroidDivider()
        Box(modifier = Modifier.weight(1f).fillMaxWidth(), content = body)
    }
}

/**
 * The queue's rows, or why there are none: the counts failing, a read of
 * the rows failing, an empty queue; nothing until the rows' count returns. It runs again only when one of those
 * changes, not for each change of the counts.
 */
@Composable
private fun BoxScope.DownloadsBody(
    session: OpenLibrary,
    counts: State<LiveValue<BridgeDownloadCounts>>,
    summary: State<String>,
    page: DownloadPageStore,
) {
    val countsFailed by remember(counts) { derivedStateOf { counts.value is LiveValue.Failed } }
    val shown = page.state
    when {
        countsFailed -> {
            CountsFailure(
                counts = counts,
                modifier = Modifier.align(Alignment.Center).padding(ThemeSpace.page).countsLayout("DownloadsBody"),
            )
        }

        shown is ListPageState.Failed -> {
            AndroidNotice(
                error = shown.error.error,
                look = NoticeLook.CENTERED,
                action = shown.error.error.retryAction(onClick = shown.error.onRetry),
                modifier = Modifier.countsLayout("DownloadsBody"),
            )
        }

        // The count is a local read, so the screen shows nothing until it returns.
        shown == ListPageState.Waiting -> {}

        shown == ListPageState.Listed(isEmpty = true) -> {
            DownloadsEmpty(modifier = Modifier.align(Alignment.Center).countsLayout("DownloadsBody"))
        }

        else -> {
            val listState = rememberLazyListState()
            // The queue's summary line is above its releases.
            val followed = remember { RowsFollowed() }
            FollowPageRows(page, listState, followed, itemsAbove = 1)
            DownloadsList(
                summary = summary,
                count = { page.positionCount },
                row = { index -> page.rowAt(index) },
                downloads = session.downloadStore,
                listState = listState,
                onCancel = { releaseId ->
                    session.messages.perform("cancel download") {
                        session.appHandle.transfersArea.cancelDownload(releaseId)
                    }
                },
                onRetry = { releaseId ->
                    session.messages.perform("retry download") {
                        session.appHandle.transfersArea.retryDownload(releaseId)
                    }
                },
                modifier = followed.modifier.countsLayout("DownloadsBody"),
            )
        }
    }
}

/** Why the queue's counts failed, while they have. */
@Composable
private fun CountsFailure(
    counts: State<LiveValue<BridgeDownloadCounts>>,
    modifier: Modifier,
) {
    val failed = counts.value as? LiveValue.Failed ?: return
    AndroidNotice(error = failed.error, modifier = modifier.countsLayout("CountsFailure"))
}

/** What the Pinning screen says when nothing is queued. */
@Composable
fun DownloadsEmpty(modifier: Modifier = Modifier) {
    AndroidContentUnavailable(
        message = stringResource(R.string.pinning_empty),
        modifier = modifier.padding(ThemeSpace.page).countsLayout("DownloadsEmpty"),
    )
}

/** The queue's counts, then what holds it back, joined with the catalog's fact separator. */
private fun queueSummaryText(
    context: Context,
    counts: BridgeDownloadCounts,
): String =
    listOfNotNull(
        context.countLabelsText(bridgePinSummaryParts(counts.total)).ifEmpty { null },
        counts.wait?.let(context::queueWaitText),
    ).joinToString(context.factSeparator())

/** The queue's summary line, which changes as its pins do; none while the queue has nothing to say. */
@Composable
private fun QueueSummary(summary: State<String>) {
    val text = summary.value
    if (text.isEmpty()) return
    Text(
        text = text,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier =
            Modifier
                .padding(
                    horizontal = ThemeSpace.edge,
                    vertical = ThemeSpace.related,
                ).countsLayout("QueueSummary"),
    )
}

/** The queue's summary, then its [count] entries in the order queued, each drawn once [row] has read it. */
@Composable
fun DownloadsList(
    summary: State<String>,
    count: () -> Int,
    row: (Int) -> BridgeDownloadOp?,
    downloads: DownloadStore,
    listState: LazyListState,
    onCancel: (String) -> Unit,
    modifier: Modifier = Modifier,
    onRetry: (String) -> Unit,
) {
    LazyColumn(state = listState, modifier = modifier.fillMaxSize().countsLayout("DownloadsList")) {
        item(key = "summary") { QueueSummary(summary) }
        // Keyed by release, so that a release stays on screen as others come and go above it.
        items(count(), key = { index -> row(index)?.releaseId ?: "download-slot-$index" }) { index ->
            val op = row(index)
            if (op == null) {
                AndroidPinningRowPlaceholder()
            } else {
                // The stream hands the row's progress View the release's bytes; nothing recomposes for them.
                AndroidPinningRow(
                    op = op,
                    progress = downloads.latestProgress(op.releaseId),
                    onCancel = { onCancel(op.releaseId) },
                    onRetry = { onRetry(op.releaseId) },
                )
            }
            AndroidDivider()
        }
    }
}
