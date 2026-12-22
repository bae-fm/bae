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

/** What the invite's dialog shows under its title: the code or what holds it, the S3 key's notes and any [error]. */
@Composable
internal fun InviteShownContent(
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
