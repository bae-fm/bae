package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LibraryHome
import fm.bae.app.session.PreparedReset
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NARROW_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout

/**
 * The warning a device reset carries, before the person confirms it: edits on
 * this device that haven't synced are discarded. [from] is where the library is
 * loaded from, null where the app has not read it.
 */
@Composable
fun DeviceResetDialog(
    prepared: PreparedReset,
    from: LibraryHome?,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = deviceResetParts(from, LocalContext.current.coreString(prepared.warningKey), onConfirm, onDismiss),
        modifier = Modifier.countsLayout("DeviceResetDialog"),
    )
}

/**
 * What the confirmation of a reset [from] the library's home says and offers: [warning] is core's line about the
 * edits the reset discards.
 */
@Composable
fun deviceResetParts(
    from: LibraryHome?,
    warning: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = NARROW_DIALOG_WIDTH,
        title =
            when (from) {
                LibraryHome.Cloud, null -> stringResource(R.string.reset_device_confirm_title)
                is LibraryHome.Computer -> stringResource(R.string.reset_from_computer_confirm_title, from.name)
            },
        message = warning,
        action = DialogAction(stringResource(R.string.reset_device_confirm), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
