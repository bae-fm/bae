package fm.bae.app.ui.tracks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import uniffi.bae_bridge_playlists.BridgeSharing

/** The choices of who sees a playlist, in the order the dialog shows them; a new playlist starts on the first. */
val SHARING_CHOICES = listOf(BridgeSharing.PRIVATE, BridgeSharing.HOUSEHOLD)

/**
 * The dialog of a playlist's name and who sees it, under [title], with a [confirmLabel] button, enabled
 * while [canConfirm] is true, that calls [onConfirm]. The New playlist and Edit playlist dialogs share it.
 */
@Composable
fun playlistDialogParts(
    title: String,
    confirmLabel: String,
    name: () -> String,
    sharing: BridgeSharing,
    error: DisplayError?,
    canConfirm: () -> Boolean,
    onNameChange: (String) -> Unit,
    onSharingChange: (BridgeSharing) -> Unit,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = title,
        content = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.page)) {
                AndroidTextField(
                    value = name(),
                    onValueChange = onNameChange,
                    label = stringResource(R.string.playlist_name),
                )
                AndroidSegmentedControl(
                    options = SHARING_CHOICES.map { stringResource(it.labelRes()) },
                    selected = SHARING_CHOICES.indexOf(sharing),
                    onSelect = { onSharingChange(SHARING_CHOICES[it]) },
                    helper = stringResource(sharing.noteRes()),
                )
                error?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
            }
        },
        action = DialogAction(confirmLabel, onConfirm, enabled = canConfirm),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
