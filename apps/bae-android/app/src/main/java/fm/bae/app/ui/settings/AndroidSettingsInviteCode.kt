package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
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
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidScanCode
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
 * One of this device's open invites, shown again. While it shows, this device
 * syncs every few seconds, so the invite's request arrives soon after it is
 * sent. [storage] is where the library is stored, which names the provider
 * the invite shares through.
 */
@Composable
internal fun AndroidSettingsInviteCode(
    session: OpenLibrary,
    invite: BridgeInvite,
    storage: BridgeStorageLocation,
    onDismiss: () -> Unit,
) {
    val scope = rememberScreenScope()
    var error by remember { mutableStateOf<DisplayError?>(null) }
    var busy by remember { mutableStateOf(false) }
    var confirmingCancel by remember { mutableStateOf(false) }
    val errors = session.errors
    // Derived, so that only the line that flips between online and offline runs what shows it.
    val line = session.syncStatusStore.line.collectAsState()
    val offline = remember(line) { derivedStateOf { line.value.isOffline } }
    // The hold ends as the dialog leaves the screen.
    val hold = remember { session.appHandle.settingsArea.holdInviteScreenSync() }
    DisposableEffect(hold) { onDispose { hold.release() } }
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
        offline = { offline.value },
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
    val wontUse = stringResource(R.string.invite_cancel_message, invite.label)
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
 * a bar saying so, or what holds it; while this device is offline, that the
 * code shows once it is online and the library is shared; then the code to
 * scan or enter on their device. Cancel invite sits beside Done.
 */
@Composable
internal fun InviteCodeDialog(
    invite: BridgeInvite,
    providerName: String,
    offline: () -> Boolean,
    error: () -> DisplayError?,
    busy: () -> Boolean,
    onCancelInvite: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            inviteCodeParts(
                invite = invite,
                providerName = providerName,
                offline = offline,
                error = error,
                busy = busy,
                onCancelInvite = onCancelInvite,
                onDismiss = onDismiss,
            ),
        modifier = Modifier.countsLayout("InviteCodeDialog"),
    )
}

@Composable
fun inviteCodeParts(
    invite: BridgeInvite,
    providerName: String,
    offline: () -> Boolean,
    error: () -> DisplayError?,
    busy: () -> Boolean,
    onCancelInvite: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val title = stringResource(R.string.invite_title)
    // Offline with nothing held: the dialog says the code waits, in place of a bar.
    val waitingOffline = invite.shown is BridgeInviteShown.Granting && invite.held == null && offline()
    return DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = title,
        message =
            if (waitingOffline) {
                stringResource(R.string.invite_offline, providerName, invite.label)
            } else {
                null
            },
        // A dialog with no content draws no content slot, whose padding the board's message-only dialog lacks.
        content =
            if (waitingOffline && invite.access !is BridgeMemberAccess.S3AccessKey && error() == null) {
                null
            } else {
                { InviteShownContent(invite, offline, error) }
            },
        action = DialogAction(stringResource(R.string.done), onDismiss),
        dismiss = DialogAction(stringResource(R.string.invite_cancel), onCancelInvite, enabled = { !busy() }),
    )
}

/** What the invite's dialog shows under its title: the code or what holds it, the S3 key's notes and any [error]. */
@Composable
private fun InviteShownContent(
    invite: BridgeInvite,
    offline: () -> Boolean,
    error: () -> DisplayError?,
) {
    val context = LocalContext.current
    Column(
        modifier = Modifier.verticalScroll(rememberScrollState()).countsLayout("InviteShownContent"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        when (val shown = invite.shown) {
            is BridgeInviteShown.Granting -> {
                InviteGranting(invite, offline)
            }

            is BridgeInviteShown.Code -> {
                AndroidScanCode(
                    instruction = stringResource(R.string.invite_scan_instruction),
                    qr = shown.code,
                    code = shown.code,
                )
            }
        }
        (invite.access as? BridgeMemberAccess.S3AccessKey)?.let { key ->
            SelectionContainer {
                InviteNote(context.coreString("core.access_key.id", mapOf("key" to key.accessKeyId)))
            }
            InviteNote(context.coreString("core.access_key.unused_invite", mapOf("key" to key.accessKeyId)))
        }
        error()?.let { AndroidNotice(it, look = NoticeLook.QUIET) }
    }
}

/**
 * Sync hasn't shared the library with the invited address yet: what holds it when something does, as a
 * refused check or a failed grant; nothing while this device is offline, which the dialog's message says;
 * else a bar saying it is being shared.
 */
@Composable
private fun InviteGranting(
    invite: BridgeInvite,
    offline: () -> Boolean,
) {
    val context = LocalContext.current
    val held = invite.held
    when {
        held != null -> {
            Text(
                text = context.coreString(held.reason.key),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.error,
            )
            held.reason.detail?.let { detail ->
                SelectionContainer { Text(text = detail, style = ThemeText.mono.style) }
            }
        }

        offline() -> {}

        else -> {
            AndroidProgress(
                title = stringResource(R.string.invite_granting, invite.label),
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

@Composable
private fun InviteNote(text: String) {
    Text(
        text = text,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.countsLayout("InviteNote"),
    )
}
