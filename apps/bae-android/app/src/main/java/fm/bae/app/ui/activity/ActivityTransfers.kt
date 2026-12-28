package fm.bae.app.ui.activity

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.peopleDoneText
import fm.bae.app.releasesDoneText
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeUploadQueueActivity

/** What the Transfers section lists: each line is its own read, and a line shows while its read has a row. */
data class TransferLines(
    val syncing: Boolean,
    /** The Syncing changes line's bar couldn't be read: the line draws none. */
    val syncingBarFailed: Boolean,
    val uploads: BridgeUploadQueueActivity?,
    val pins: BridgeDownloadQueueActivity?,
    val metadata: BridgeMetadataActivity?,
) {
    /** The section shows: sync is moving, a queue's batch holds a release, or anyone is left to download. */
    val shown: Boolean get() = syncing || uploads != null || pins != null || metadata != null
}

internal fun LazyListScope.transferRows(
    lines: TransferLines,
    words: ActivityWords,
    bar: (BridgeActivityLine) -> LatestSource<Double>,
    onOpenDownloads: () -> Unit,
    onSetDownloadsPaused: (Boolean) -> Unit,
) {
    if (!lines.shown) return
    item { AndroidEyebrow(LocalContext.current.coreString("core.activity.transfers")) }
    if (lines.syncing) {
        item {
            val source = bar(BridgeActivityLine.SYNCING_CHANGES)
            AndroidTransferLine(
                title = LocalContext.current.coreString("core.activity.syncing"),
                count = null,
                // A source whose read failed holds no share, and a followed bar with none is gone.
                share =
                    if (lines.syncingBarFailed) {
                        TransferShare.Followed(source)
                    } else {
                        TransferShare.FollowedOrMoving(source)
                    },
            )
        }
    }
    lines.uploads?.let { uploads ->
        item {
            val context = LocalContext.current
            AndroidTransferLine(
                title = context.coreString("core.activity.uploading"),
                count = words.uploadsWait ?: context.releasesDoneText(uploads.batch),
                share = TransferShare.Followed(bar(BridgeActivityLine.UPLOADS)),
            )
        }
    }
    lines.pins?.let { pins ->
        item {
            val context = LocalContext.current
            val paused = pins.paused
            AndroidTransferLine(
                title = context.coreString("core.activity.pinning"),
                count = words.pinsWait ?: context.releasesDoneText(pins.batch),
                share = TransferShare.Followed(bar(BridgeActivityLine.PINS)),
                modifier = Modifier.clickable(onClick = onOpenDownloads),
                end = { PausePinning(paused = paused, onClick = { onSetDownloadsPaused(!paused) }) },
            )
        }
    }
    lines.metadata?.let { metadata ->
        item {
            val context = LocalContext.current
            AndroidTransferLine(
                title = context.coreString("core.activity.downloading_metadata"),
                count = words.metadataWait ?: context.peopleDoneText(metadata.batch),
                share = TransferShare.Fixed(metadata.share),
            )
        }
    }
}

/** What fills a transfer line's bar. */
sealed interface TransferShare {
    /** The share of a queue's batch of bytes done, which [source], core's stream, fills. */
    data class Followed(
        val source: LatestSource<Double>,
    ) : TransferShare

    /**
     * The share [source], core's stream, fills, and a moving bar while it holds none, as for syncing while
     * nothing counts it.
     */
    data class FollowedOrMoving(
        val source: LatestSource<Double>,
    ) : TransferShare

    /** A share that changes only as the line's count does. */
    data class Fixed(
        val share: Double,
    ) : TransferShare
}

/**
 * A transfer's line: its words, and at the end its [count] of what is done, or what it waits for, none for
 * a transfer that counts nothing, then [end], and under them the bar of its [share].
 */
@Composable
fun AndroidTransferLine(
    title: String,
    count: String?,
    share: TransferShare,
    modifier: Modifier = Modifier,
    end: (@Composable () -> Unit)? = null,
) {
    Column(
        modifier = modifier.fillMaxWidth().padding(vertical = ThemeSpace.related).countsLayout("AndroidTransferLine"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = title, style = ThemeText.body.style, modifier = Modifier.weight(1f))
            count?.let {
                Text(text = it, style = ThemeText.body.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            end?.invoke()
        }
        ShareBar(share, description = title)
    }
}

/**
 * The Pinning line's tonal Pause, or Resume while pinning is paused: a 32dp disc whose
 * touch area is the usual 48dp.
 */
@Composable
fun PausePinning(
    paused: Boolean,
    onClick: () -> Unit,
) {
    AndroidIconButton(
        icon = if (paused) SymbolIcons.PlayArrow else SymbolIcons.Pause,
        contentDescription = stringResource(if (paused) R.string.resume else R.string.pause),
        onClick = onClick,
        glyph = ThemeIcon.medium,
        tonal = true,
        modifier = Modifier.countsLayout("PausePinning"),
    )
}
