package fm.bae.app.ui.welcome

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeSavedRestoreCodeInfo
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * Asks before deleting [entry]'s code, saying it goes from this phone only
 * and that the library and its storage stay.
 */
@Composable
internal fun AndroidWelcomeSavedCode(
    entry: SavedRestoreEntry,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = deleteSavedCodeParts(entry, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("AndroidWelcomeSavedCode"),
    )
}

/** The confirmation's words and its buttons, Cancel and the destructive Delete, apart from the window they show in. */
@Composable
fun deleteSavedCodeParts(
    entry: SavedRestoreEntry,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.onboarding_saved_code_delete_title),
        message = deleteSavedCodeMessage(entry),
        action = DialogAction(stringResource(R.string.onboarding_saved_code_delete), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )

/** The confirmation's message: it names the library a readable code is for. */
@Composable
private fun deleteSavedCodeMessage(entry: SavedRestoreEntry): String =
    when (entry) {
        is SavedRestoreEntry.Readable -> {
            val info = entry.saved.info
            stringResource(info.deleteBodyRes(), info.name)
        }

        is SavedRestoreEntry.Unreadable -> {
            stringResource(R.string.onboarding_saved_code_delete_body_unusable)
        }
    }

/**
 * What deleting a readable code leaves alone: the cloud, or the computer that keeps the library, which a code can
 * leave unnamed.
 */
@StringRes
private fun BridgeSavedRestoreCodeInfo.deleteBodyRes(): Int =
    when (location) {
        is BridgeStorageLocation.OwnComputer, null -> {
            R.string.onboarding_saved_code_delete_body_on_computer
        }

        is BridgeStorageLocation.S3, is BridgeStorageLocation.Dropbox, is BridgeStorageLocation.OneDrive,
        is BridgeStorageLocation.CloudKit, is BridgeStorageLocation.StorageService,
        -> {
            R.string.onboarding_saved_code_delete_body
        }
    }
