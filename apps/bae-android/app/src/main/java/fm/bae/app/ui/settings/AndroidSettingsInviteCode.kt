package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.performBridgeAction
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_shared.BridgeStorageLocation

private val logger = BaeLogger("bae.AndroidSettingsInviteCode")

/**
 * One of this device's open invites, shown again. [storage] is where the
 * library is stored, which names the provider the invite shares through.
 * [readFailure] is why the invite's read failed, while it has.
 */
@Composable
internal fun AndroidSettingsInviteCode(
    session: OpenLibrary,
    invite: BridgeInvite,
    storage: BridgeStorageLocation,
    readFailure: () -> DisplayError?,
    onDismiss: () -> Unit,
) {
    val scope = rememberScreenScope()
    var error by remember { mutableStateOf<DisplayError?>(null) }
    var busy by remember { mutableStateOf(false) }
    var confirmingCancel by remember { mutableStateOf(false) }
    val errors = session.errors
    val computerAway = session.syncStatusStore.computerAway()
    if (confirmingCancel) {
        CancelInviteConfirmDialog(
            invite = invite,
            onConfirm = {
                confirmingCancel = false
                busy = true
                error = null
                scope.launch {
                    // Once the invite is cancelled, its live query returns no invite, and the screen closes
                    // this dialog.
                    performBridgeAction(logger, "cancel an invite", errors, { error = it }) {
                        session.appHandle.settingsArea.cancelInvite(invite.id)
                    }
                    busy = false
                }
            },
            onDismiss = { confirmingCancel = false },
        )
        return
    }
    InviteCodeDialog(
        invite = invite,
        providerName = cloudProviderLabel(storageProvider(storage)),
        computerAway = { computerAway.value },
        readFailure = readFailure,
        error = { error },
        busy = { busy },
        onCancelInvite = { confirmingCancel = true },
        onDismiss = onDismiss,
    )
}

/**
 * Asks before cancelling a shown invite. On S3 it names the invite's key: bae
 * keeps no record of it afterwards, so the person deletes it in the
 * provider's console.
 */
@Composable
internal fun CancelInviteConfirmDialog(
    invite: BridgeInvite,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = cancelInviteParts(invite = invite, onConfirm = onConfirm, onDismiss = onDismiss),
        modifier = Modifier.countsLayout("CancelInviteConfirmDialog"),
    )
}

@Composable
fun cancelInviteParts(
    invite: BridgeInvite,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val context = LocalContext.current
    val forgetLine =
        (invite.access as? BridgeMemberAccess.S3AccessKey)?.let { key ->
            context.coreString("core.access_key.forget", mapOf("key" to key.accessKeyId))
        }
    val wontUse =
        invite.label?.let { stringResource(R.string.invite_cancel_message, it) }
            ?: invite.cancelLine(context)
    return DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = context.coreString("core.invite.cancel_confirm.title"),
        message = if (forgetLine == null) wontUse else "$wontUse\n\n$forgetLine",
        action = DialogAction(stringResource(R.string.invite_cancel), onConfirm),
        dismiss = DialogAction(context.coreString("core.invite.cancel_confirm.keep"), onDismiss),
    )
}

/**
 * The invite's dialog: while sync shares the library with the invited address,
 * a bar saying so, or what holds it; while that waits for this device to reach
 * its storage, that the code shows once it is online and the library is shared;
 * then the code to scan or enter on their device, with a notice while the computer
 * that keeps the library does not answer. Cancel invite sits beside Done.
 * While the invite's read has failed, the dialog says why in place of all that.
 */
@Composable
internal fun InviteCodeDialog(
    invite: BridgeInvite,
    providerName: String,
    computerAway: () -> String?,
    readFailure: () -> DisplayError?,
    error: () -> DisplayError?,
    busy: () -> Boolean,
    onCancelInvite: () -> Unit,
    onDismiss: () -> Unit,
) {
    val unread = readFailure()
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            if (unread == null) {
                inviteCodeParts(
                    invite = invite,
                    providerName = providerName,
                    computerAway = computerAway,
                    error = error,
                    busy = busy,
                    onCancelInvite = onCancelInvite,
                    onDismiss = onDismiss,
                )
            } else {
                inviteUnreadParts(failure = unread, cancelFailure = error, onDismiss = onDismiss)
            },
        modifier = Modifier.countsLayout("InviteCodeDialog"),
    )
}

/** The invite's dialog while its read has returned no invite and has failed. */
@Composable
internal fun InviteUnreadDialog(
    failure: DisplayError,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = inviteUnreadParts(failure = failure, cancelFailure = { null }, onDismiss = onDismiss),
        modifier = Modifier.countsLayout("InviteUnreadDialog"),
    )
}

/**
 * Why the invite can't be read, and why a cancel failed, with Done. There is no
 * Cancel invite, as the failed read gives no invite to cancel.
 */
@Composable
private fun inviteUnreadParts(
    failure: DisplayError,
    cancelFailure: () -> DisplayError?,
    onDismiss: () -> Unit,
) = DialogParts(
    width = WIDE_DIALOG_WIDTH,
    title = stringResource(R.string.invite_title),
    content = {
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
            AndroidNotice(failure, look = NoticeLook.QUIET)
            cancelFailure()?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
        }
    },
    action = DialogAction(stringResource(R.string.done), onDismiss),
)

@Composable
fun inviteCodeParts(
    invite: BridgeInvite,
    providerName: String,
    computerAway: () -> String?,
    error: () -> DisplayError?,
    busy: () -> Boolean,
    onCancelInvite: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val title = stringResource(R.string.invite_title)
    // The dialog's message says the code waits for the grant to its address, in place of a bar.
    val waitingAddress = invite.label.takeIf { invite.shown is BridgeInviteShown.WaitingForStorage }
    return DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = title,
        message = waitingAddress?.let { stringResource(R.string.invite_offline, providerName, it) },
        // A dialog with no content draws no content slot, whose padding the board's message-only dialog lacks.
        content =
            if (waitingAddress != null && invite.access !is BridgeMemberAccess.S3AccessKey && error() == null) {
                null
            } else {
                { AndroidInvite(invite, computerAway, error) }
            },
        action = DialogAction(stringResource(R.string.done), onDismiss),
        dismiss = DialogAction(stringResource(R.string.invite_cancel), onCancelInvite, enabled = { !busy() }),
    )
}
