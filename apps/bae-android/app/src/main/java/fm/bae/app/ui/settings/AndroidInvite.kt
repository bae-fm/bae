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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.AndroidScanCode
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeMemberAccess

/**
 * What the invite's dialog shows under its title: the code or what holds it, the S3 key's notes and any [error].
 * [computerAway] names the computer that keeps the library while it does not answer, which the code waits for.
 */
@Composable
internal fun AndroidInvite(
    invite: BridgeInvite,
    computerAway: () -> String?,
    error: () -> DisplayError?,
) {
    val context = LocalContext.current
    Column(
        modifier = Modifier.verticalScroll(rememberScrollState()).countsLayout("AndroidInvite"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        when (val shown = invite.shown) {
            is BridgeInviteShown.Granting -> {
                InviteGranting(invite)
            }

            // The dialog's message says what the grant to an address waits on.
            is BridgeInviteShown.WaitingForStorage -> {
                if (invite.label == null) InviteGranting(invite)
            }

            is BridgeInviteShown.Code -> {
                AndroidScanCode(
                    instruction = stringResource(R.string.invite_scan_instruction),
                    qr = shown.code,
                    code = shown.code,
                )
                ComputerAwayNotice(computerAway)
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
 * Sync hasn't granted the invite's access yet: what holds it when something does, as a refused check or a failed
 * grant; else a bar saying that the library is being shared with the invited address, or that the invite is being made
 * where it has no address.
 */
@Composable
private fun InviteGranting(invite: BridgeInvite) {
    val context = LocalContext.current
    val held = invite.held
    if (held != null) {
        AndroidNotice(
            DisplayError(context.coreString(held.reason.key), held.reason.detail),
            look = NoticeLook.QUIET,
        )
    } else {
        AndroidProgress(
            title =
                invite.label?.let { stringResource(R.string.invite_granting, it) }
                    ?: context.coreString("core.invite.making"),
            modifier = Modifier.fillMaxWidth(),
        )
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
