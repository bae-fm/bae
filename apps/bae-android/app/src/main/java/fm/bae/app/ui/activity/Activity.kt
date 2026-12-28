package fm.bae.app.ui.activity

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.ActivityProblemId
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.ErrorDetails
import fm.bae.app.ui.components.ErrorDetailsDialog
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.NoticeButtons
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.NoticeTextInset
import fm.bae.app.ui.components.RingShare
import fm.bae.app.ui.components.StatusGlyph
import fm.bae.app.ui.components.StatusGlyphSet
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.glyph
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_sync.BridgeActivityMark
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeRingLine
import uniffi.bae_bridge_sync.bridgeActivityMark

/** The button's mark for what this device is doing: core's, with what its ring shows. */
private sealed interface ActivityButtonMark {
    data class Ring(
        val share: RingShare,
    ) : ActivityButtonMark

    data object Pause : ActivityButtonMark
}

/**
 * What the Activity button's ring shows for core's [ring]: the share of the line it names, from the stream [bar] that
 * line's bar follows, or from [metadata], the Downloading metadata line's own read, and a turning arc while there is
 * none.
 */
fun ringShare(
    ring: BridgeActivityRing,
    bar: (BridgeActivityLine) -> LatestSource<Double>,
    metadata: BridgeMetadataActivity?,
): RingShare {
    fun followed(line: BridgeActivityLine) = RingShare.Followed(bar(line), turnsWithoutShare = true)
    return when (ring) {
        BridgeActivityRing.Turns -> {
            RingShare.Turning
        }

        is BridgeActivityRing.Fills -> {
            when (ring.line) {
                BridgeRingLine.UPLOADING -> {
                    followed(BridgeActivityLine.UPLOADS)
                }

                BridgeRingLine.PINNING -> {
                    followed(BridgeActivityLine.PINS)
                }

                BridgeRingLine.MOVING_TO_THIS_DEVICE -> {
                    followed(BridgeActivityLine.MOVING_TO_THIS_DEVICE)
                }

                BridgeRingLine.DOWNLOADING_METADATA -> {
                    metadata?.let { RingShare.Fixed(it.share) } ?: RingShare.Turning
                }

                BridgeRingLine.SYNCING_CHANGES -> {
                    followed(BridgeActivityLine.SYNCING_CHANGES)
                }
            }
        }
    }
}

/** The button's icon for what the library does or needs: a warning alone when only a problem is listed. */
@Composable
private fun ActivityButton(
    mark: ActivityButtonMark?,
    needsAttention: Boolean,
    onClick: () -> Unit,
) {
    val label = LocalContext.current.coreString("core.activity.title")
    val warning = StatusTone.WARNING.glyph(StatusGlyphSet.MATERIAL)
    val onlyAttention = needsAttention && mark == null
    if (onlyAttention && warning != null) {
        AndroidIconButton(
            icon = warning,
            contentDescription = label,
            onClick = onClick,
            tone = IconTone.WARNING,
            glyph = ThemeIcon.large,
            modifier = Modifier.countsLayout("ActivityButton"),
        )
    } else {
        AndroidIconButton(
            onClick = onClick,
            modifier = Modifier.semantics { contentDescription = label }.countsLayout("ActivityButton"),
        ) {
            ActivityGlyph(mark = mark, needsAttention = needsAttention)
        }
    }
}

/**
 * The Activity sheet's place in the library's top bar: core's mark for what this device is doing, a
 * progress ring or a pause symbol, a warning symbol while a problem the person hasn't dismissed is
 * listed, both, or nothing. Tapping it opens the sheet.
 *
 * The sheet stays open once the last thing that showed the button is gone, saying everything is up to
 * date, until the person closes it.
 */
@Composable
fun AndroidActivityButton(
    store: SyncActivityStore,
    app: List<AppProblem>,
    dismissed: Set<ActivityProblemId>,
    onDismissProblem: (ActivityProblemId) -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDownloads: () -> Unit,
    onSetDownloadsPaused: (Boolean) -> Unit,
) {
    // The button reads only what it shows, so a change to the indicator or the error that shows the same runs it
    // no more.
    val indicator = store.indicator.collectAsState()
    val error = store.error.collectAsState()
    val metadata = store.metadata.collectAsState()
    var listShown by rememberSaveable { mutableStateOf(false) }
    val look by remember(app, dismissed) {
        derivedStateOf {
            val mark =
                indicator.value?.let { bridgeActivityMark(it, listShown) }?.let {
                    when (it) {
                        is BridgeActivityMark.Ring -> {
                            ActivityButtonMark.Ring(ringShare(it.ring, store::bar, metadata.value))
                        }

                        BridgeActivityMark.Pause -> {
                            ActivityButtonMark.Pause
                        }
                    }
                }
            ActivityLook(
                mark = mark,
                needsAttention = activityProblems(app, indicator.value, error.value, dismissed).needsAttention,
            )
        }
    }
    val (mark, needsAttention) = look
    var details by remember { mutableStateOf<ErrorDetails?>(null) }
    if (mark != null || needsAttention) {
        ActivityButton(mark, needsAttention) { listShown = true }
    }
    if (listShown) {
        AndroidActivitySheet(
            app = app,
            dismissed = dismissed,
            store = store,
            onDismiss = { listShown = false },
            onDismissProblem = onDismissProblem,
            onOpenDetails = {
                listShown = false
                details = it
            },
            onOpenSettings = {
                listShown = false
                onOpenSettings()
            },
            onOpenDownloads = {
                listShown = false
                onOpenDownloads()
            },
            onSetDownloadsPaused = onSetDownloadsPaused,
        )
    }
    // Outside the sheet: a dialog opened from inside it would close with it.
    details?.let { shown -> ErrorDetailsDialog(shown, onDismiss = { details = null }) }
}

/** What the Activity button shows: core's mark and whether a problem waits. */
private data class ActivityLook(
    val mark: ActivityButtonMark?,
    val needsAttention: Boolean,
)

/** The ring or the pause symbol, the warning, or both. */
@Composable
private fun ActivityGlyph(
    mark: ActivityButtonMark?,
    needsAttention: Boolean,
) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.countsLayout("ActivityGlyph"),
    ) {
        when (mark) {
            is ActivityButtonMark.Ring -> {
                AndroidProgressRing(mark.share)
            }

            ActivityButtonMark.Pause -> {
                Icon(
                    imageVector = SymbolIcons.Pause,
                    contentDescription = null,
                    modifier = Modifier.size(ThemeIcon.large),
                )
            }

            null -> {}
        }
        if (needsAttention) {
            StatusGlyph(StatusTone.WARNING, size = ThemeIcon.large)
        }
    }
}

@Composable
private fun AndroidActivitySheet(
    app: List<AppProblem>,
    dismissed: Set<ActivityProblemId>,
    store: SyncActivityStore,
    onDismiss: () -> Unit,
    onDismissProblem: (ActivityProblemId) -> Unit,
    onOpenDetails: (ErrorDetails) -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDownloads: () -> Unit,
    onSetDownloadsPaused: (Boolean) -> Unit,
) {
    // Each line is its own read, collected here and not by the button, so a change to a line redraws only the sheet.
    val indicator by store.indicator.collectAsState()
    val error by store.error.collectAsState()
    val problems = activityProblems(app, indicator, error, dismissed)
    val syncing by store.syncing.collectAsState()
    val syncingBarFailed by store.syncingBarFailed.collectAsState()
    val uploads by store.uploads.collectAsState()
    val pins by store.pins.collectAsState()
    val metadata by store.metadata.collectAsState()
    AndroidSheet(onDismiss = onDismiss, modifier = Modifier.countsLayout("AndroidActivitySheet")) {
        AndroidActivity(
            problems = problems,
            app = app,
            lines = TransferLines(syncing, syncingBarFailed, uploads, pins, metadata),
            words = activityWords(LocalContext.current, indicator, uploads, pins, metadata),
            error = error,
            bar = store::bar,
            onDismissProblem = onDismissProblem,
            onOpenDetails = onOpenDetails,
            onOpenSettings = onOpenSettings,
            onOpenDownloads = onOpenDownloads,
            onSetDownloadsPaused = onSetDownloadsPaused,
        )
    }
}

/**
 * What needs the person first, each problem a quiet row with an × that takes it out of the sheet and
 * a tap that opens its explanation, then what is moving, or that everything is up to date.
 */
@Composable
fun AndroidActivity(
    problems: ActivityProblems,
    app: List<AppProblem>,
    lines: TransferLines,
    words: ActivityWords,
    error: DisplayError?,
    bar: (BridgeActivityLine) -> LatestSource<Double>,
    onDismissProblem: (ActivityProblemId) -> Unit,
    onOpenDetails: (ErrorDetails) -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDownloads: () -> Unit,
    onSetDownloadsPaused: (Boolean) -> Unit,
) {
    val context = LocalContext.current
    LazyColumn(
        modifier = Modifier.fillMaxWidth().countsLayout("AndroidActivity"),
        contentPadding = PaddingValues(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = ThemeSpace.edge),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        item {
            Text(text = context.coreString("core.activity.title"), style = ThemeText.heading.style)
        }
        if (problems.needsAttention) {
            item {
                NeedsAttention(
                    problems = problems,
                    app = app,
                    failure = words.failure,
                    fullDisk = words.fullDisk,
                    error = error,
                    onDismissProblem = onDismissProblem,
                    onOpenDetails = onOpenDetails,
                    onOpenSettings = onOpenSettings,
                )
            }
        }
        transferRows(lines, words, bar, onOpenDownloads, onSetDownloadsPaused)
        if (!problems.needsAttention && !lines.shown) {
            item { SecondaryLine(context.coreString("core.activity.idle")) }
        }
    }
}

/**
 * The label, then a row for each problem not dismissed with a line between rows, the lines inset
 * to start where the words do.
 */
@Composable
private fun NeedsAttention(
    problems: ActivityProblems,
    app: List<AppProblem>,
    failure: DisplayError?,
    fullDisk: DisplayError?,
    error: DisplayError?,
    onDismissProblem: (ActivityProblemId) -> Unit,
    onOpenDetails: (ErrorDetails) -> Unit,
    onOpenSettings: () -> Unit,
) {
    val context = LocalContext.current
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        modifier = Modifier.countsLayout("NeedsAttention"),
    ) {
        AndroidEyebrow(context.coreString("core.activity.attention"))
        Column {
            problems.shown.forEachIndexed { index, id ->
                if (index > 0) AndroidDivider(modifier = Modifier.padding(start = NoticeTextInset))
                ProblemRow(
                    id = id,
                    app = app,
                    failure = failure,
                    fullDisk = fullDisk,
                    error = error,
                    onDismiss = { onDismissProblem(id) },
                    onOpenDetails = onOpenDetails,
                    onOpenSettings = onOpenSettings,
                )
            }
        }
    }
}

/**
 * The quiet row for problem [id], with an × that calls [onDismiss] and a tap that hands its
 * explanation to [onOpenDetails].
 */
@Composable
private fun ProblemRow(
    id: ActivityProblemId,
    app: List<AppProblem>,
    failure: DisplayError?,
    fullDisk: DisplayError?,
    error: DisplayError?,
    onDismiss: () -> Unit,
    onOpenDetails: (ErrorDetails) -> Unit,
    onOpenSettings: () -> Unit,
) {
    val context = LocalContext.current
    val appProblem = app.firstOrNull { it.id == id }
    if (appProblem != null) {
        AndroidNotice(
            title = appProblem.title,
            advice = appProblem.advice,
            error = appProblem.error,
            look = NoticeLook.QUIET,
            onDismiss = onDismiss,
            onOpenDetails = onOpenDetails,
            modifier = Modifier.countsLayout("ProblemRow"),
        )
    } else if (id == ActivityProblemId.SYNC_STATUS_UNREAD) {
        error?.let { unread ->
            AndroidNotice(
                title = stringResource(R.string.settings_sync_unreadable),
                advice = null,
                error = unread,
                look = NoticeLook.QUIET,
                onDismiss = onDismiss,
                onOpenDetails = onOpenDetails,
            )
        }
    } else if (id == ActivityProblemId.FULL_DISK) {
        fullDisk?.let {
            AndroidNotice(
                title = context.coreString("core.activity.change_not_saved"),
                advice = null,
                error = it,
                look = NoticeLook.QUIET,
                onDismiss = onDismiss,
                onOpenDetails = onOpenDetails,
                modifier = Modifier.countsLayout("ProblemRow"),
            )
        }
    } else {
        failure?.let {
            val open = ErrorAction(context.coreString("core.activity.open_settings"), onClick = onOpenSettings)
            AndroidNotice(
                error = it,
                action = open,
                tone = StatusTone.WARNING,
                look = NoticeLook.QUIET,
                onDismiss = onDismiss,
                onOpenDetails = onOpenDetails,
                buttons = NoticeButtons.BELOW,
                modifier = Modifier.countsLayout("ProblemRow"),
            )
        }
    }
}

@Composable
private fun SecondaryLine(text: String) {
    Text(
        text = text,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.countsLayout("SecondaryLine"),
    )
}
