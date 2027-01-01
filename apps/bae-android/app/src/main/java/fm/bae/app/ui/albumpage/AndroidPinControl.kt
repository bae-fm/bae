package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LibraryHome
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidCheckbox
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.storage.DownloadProgress
import fm.bae.app.ui.storage.PinQueuedText
import fm.bae.app.ui.storage.PinWaitNotice
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge_albums.BridgeReleaseDownloadStatus
import uniffi.bae_bridge_transfers.BridgeDownloadTransferProgress

/**
 * The shown release's download control; nothing when core offers none for the
 * release, as it offers none for one this device can't play.
 */
@Composable
internal fun AndroidDownloadControlContainer(
    session: OpenLibrary,
    releaseId: String,
    status: BridgeReleaseDownloadStatus?,
) {
    if (status == null) return
    AndroidPinControl(
        status = status,
        // Progress arrives through the download snapshot.
        progress = session.downloadStore.latestProgress(releaseId),
        onCancel = {
            session.messages.perform("cancel download") { session.appHandle.transfersArea.cancelDownload(releaseId) }
        },
        onRetry = {
            session.messages.perform("retry download") { session.appHandle.transfersArea.retryDownload(releaseId) }
        },
        modifier = Modifier.countsLayout("AndroidDownloadControlContainer"),
    )
}

/**
 * A pin under way or failed: Queued to pin with Cancel, Pinning with its bar and Cancel pinning, or
 * Could not pin with Retry and Cancel. A pin that waits for an original on the computer that keeps the library
 * says Waiting to pin and what is wrong with it, with Retry and Cancel pinning. A release that is not pinned, or is
 * pinned, shows nothing here: the album's menu offers Pin or Unpin for it.
 */
@Composable
fun AndroidPinControl(
    status: BridgeReleaseDownloadStatus,
    progress: LatestSource<BridgeDownloadTransferProgress>,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
    onRetry: () -> Unit,
) {
    when (status) {
        BridgeReleaseDownloadStatus.Available, BridgeReleaseDownloadStatus.Downloaded -> {}

        BridgeReleaseDownloadStatus.Queued -> {
            Row(
                horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
                verticalAlignment = Alignment.CenterVertically,
                modifier = modifier.countsLayout("AndroidPinControl"),
            ) {
                PinQueuedText()
                CancelPinButton(stringResource(R.string.cancel), onCancel)
            }
        }

        BridgeReleaseDownloadStatus.Downloading -> {
            Column(
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                modifier = modifier.countsLayout("AndroidPinControl"),
            ) {
                DownloadProgress(
                    progress,
                    label = stringResource(R.string.pinning),
                    gap = ThemeSpace.compact,
                    modifier = Modifier.fillMaxWidth(),
                )
                CancelPinButton(stringResource(R.string.pin_cancel), onCancel)
            }
        }

        is BridgeReleaseDownloadStatus.Waiting -> {
            Column(
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                modifier = modifier.countsLayout("AndroidPinControl"),
            ) {
                PinWaitNotice(status.original, onRetry)
                CancelPinButton(stringResource(R.string.pin_cancel), onCancel)
            }
        }

        is BridgeReleaseDownloadStatus.Failed -> {
            Column(
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
                modifier = modifier.countsLayout("AndroidPinControl"),
            ) {
                AndroidNotice(
                    title = stringResource(R.string.pin_failed),
                    advice = null,
                    error = LocalContext.current.displayError(status.error),
                    action = ErrorAction(stringResource(R.string.retry), onClick = onRetry),
                    look = NoticeLook.QUIET,
                )
                CancelPinButton(stringResource(R.string.cancel), onCancel)
            }
        }
    }
}

@Composable
private fun CancelPinButton(
    label: String,
    onCancel: () -> Unit,
) {
    AndroidButton(
        kind = ButtonKind.OUTLINED,
        onClick = onCancel,
        modifier = Modifier.countsLayout("CancelPinButton"),
    ) { Text(label) }
}

/**
 * Asks before Unpin removes the release's files from this phone, and says that they stay at [home]. [onConfirm] hears whether "Don't
 * show this again" was ticked; Cancel and dismissing change nothing, ticked or not.
 */
@Composable
fun AndroidAlbumUnpin(
    home: LibraryHome,
    onConfirm: (dontShowAgain: Boolean) -> Unit,
    onDismiss: () -> Unit,
) {
    var dontShowAgain by remember { mutableStateOf(false) }
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = unpinParts(home, { dontShowAgain }, { dontShowAgain = it }, { onConfirm(dontShowAgain) }, onDismiss),
        modifier = Modifier.countsLayout("AndroidAlbumUnpin"),
    )
}

/** What the unpin confirmation says and offers, with its "Don't show this again" box [dontShowAgain] ticked or not. */
@Composable
fun unpinParts(
    home: LibraryHome,
    dontShowAgain: () -> Boolean,
    onDontShowAgainChange: (Boolean) -> Unit,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.unpin_confirm_title),
        message =
            when (home) {
                LibraryHome.Cloud -> stringResource(R.string.unpin_confirm_body)
                is LibraryHome.Computer -> stringResource(R.string.unpin_confirm_body_on_computer, home.name)
            },
        content = {
            AndroidCheckbox(
                label = stringResource(R.string.dont_show_again),
                checked = dontShowAgain(),
                onCheckedChange = onDontShowAgainChange,
            )
        },
        action = DialogAction(stringResource(R.string.unpin), onConfirm),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
