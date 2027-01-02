package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NARROW_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_shared.BridgeResetWords

/**
 * The question before a device reset, which names where the library is loaded from in [words], and its warning, the
 * `Core` table key [warningKey]: edits on this device that haven't synced are discarded.
 */
@Composable
fun DeviceResetDialog(
    words: BridgeResetWords,
    warningKey: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            deviceResetParts(
                context.coreString(words.question),
                context.coreString(warningKey),
                onConfirm,
                onDismiss,
            ),
        modifier = Modifier.countsLayout("DeviceResetDialog"),
    )
}

/**
 * What the confirmation of a reset says and offers: [question] names where it loads the library from, and [warning] is
 * core's line about the edits it discards.
 */
@Composable
fun deviceResetParts(
    question: String,
    warning: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = NARROW_DIALOG_WIDTH,
        title = question,
        message = warning,
        action = DialogAction(stringResource(R.string.reset_device_confirm), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
