package fm.bae.app.ui.storage

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.displayError
import fm.bae.app.factSeparator
import fm.bae.app.formatFileSize
import fm.bae.app.requireDisplayableByteCount
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidInlineIconButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidPlaceholderRow
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.PlaceholderLine
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge_shared.BridgeAwaitedOriginal
import uniffi.bae_bridge_shared.bridgeAwaitedOriginalLine
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgeDownloadState
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress

@Composable
fun AndroidPinningRow(
    op: BridgeDownloadOp,
    progress: LatestSource<BridgeDownloadTransferProgress>,
    onCancel: () -> Unit,
    onRetry: () -> Unit,
) {
    val context = LocalContext.current
    val release = op.release
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(ROW_PADDING)
                .countsLayout("AndroidPinningRow"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            if (release != null) {
                Text(
                    text = release.title,
                    style = ThemeText.rowTitle.style,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
            } else {
                Text(
                    text = context.coreString("core.queue.release_missing"),
                    style = ThemeText.androidRowTitle.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
            }
            AndroidInlineIconButton(SymbolIcons.Close, stringResource(R.string.cancel), onCancel)
        }
        Text(
            text = op.detailText(context),
            style = ThemeText.detail.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        DownloadRowState(op.state, progress, onRetry)
    }
}

/**
 * The space of a pinning row that the list has not read yet: its title beside the cancel button, its detail and the
 * line of a queued pin's state.
 */
@Composable
fun AndroidPinningRowPlaceholder() {
    AndroidPlaceholderRow(
        padding = ROW_PADDING,
        picture = null,
        modifier = Modifier.countsLayout("AndroidPinningRowPlaceholder"),
        lineGap = ThemeSpace.inline,
    ) {
        // The cancel button beside the title is as tall as its icon.
        PlaceholderLine(ThemeText.rowTitle.style, modifier = Modifier.heightIn(min = ThemeIcon.medium))
        PlaceholderLine(ThemeText.detail.style)
        PlaceholderLine(ThemeText.detail.style)
    }
}

/** The padding around a pinning row. */
private val ROW_PADDING = PaddingValues(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group)

@Composable
private fun DownloadRowState(
    state: BridgeDownloadState,
    progress: LatestSource<BridgeDownloadTransferProgress>,
    onRetry: () -> Unit,
) {
    when (state) {
        BridgeDownloadState.Queued -> {
            PinQueuedText(modifier = Modifier.countsLayout("DownloadRowState"))
        }

        BridgeDownloadState.Active -> {
            DownloadProgress(
                progress,
                label = null,
                gap = ThemeSpace.line,
                modifier = Modifier.padding(top = ThemeSpace.inline).countsLayout("DownloadRowState"),
            )
        }

        is BridgeDownloadState.Waiting -> {
            PinWaitNotice(state.original, onRetry, modifier = Modifier.countsLayout("DownloadRowState"))
        }

        is BridgeDownloadState.Failed -> {
            AndroidNotice(
                title = stringResource(R.string.pin_failed),
                advice = null,
                error = LocalContext.current.displayError(state.error),
                action = ErrorAction(stringResource(R.string.retry), onClick = onRetry),
                look = NoticeLook.QUIET,
                modifier = Modifier.countsLayout("DownloadRowState"),
            )
        }
    }
}

/**
 * "Waiting to pin", what is wrong with the [original] the pin waits for and Retry, shown on a pin's row and the
 * album-detail control.
 */
@Composable
fun PinWaitNotice(
    original: BridgeAwaitedOriginal,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
) {
    AndroidNotice(
        title = LocalContext.current.coreString("ui.storage.waiting_to_pin"),
        advice = LocalContext.current.coreString(bridgeAwaitedOriginalLine(original)),
        error = null,
        action = ErrorAction(stringResource(R.string.retry), onClick = onRetry),
        tone = StatusTone.WARNING,
        look = NoticeLook.QUIET,
        modifier = modifier.countsLayout("PinWaitNotice"),
    )
}

/** "Queued to pin", shown on a queued row and the album-detail control. */
@Composable
fun PinQueuedText(modifier: Modifier = Modifier) {
    Text(
        text = stringResource(R.string.pin_queued),
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = modifier.countsLayout("PinQueuedText"),
    )
}

/**
 * The file count and size core stored when the person queued the pin. The row shows them after the library no
 * longer has the release.
 */
private fun BridgeDownloadOp.detailText(context: Context): String {
    val files =
        context.resources.getQuantityString(
            R.plurals.pin_file_count,
            fileCount.toInt(),
            fileCount.toInt(),
        )
    return "$files${context.factSeparator()}${context.formatFileSize(totalSize.requireDisplayableByteCount())}"
}
