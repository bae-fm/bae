package fm.bae.app.ui.playback

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.CastStart
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidPinField
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.TextFieldKind
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.focusOnShow
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.bridgeAirplayCodeDigits
import uniffi.bae_bridge_playback.bridgeAirplayCodeFieldKey
import uniffi.bae_bridge_playback.bridgeAirplayCodeFits
import uniffi.bae_bridge_playback.bridgeAirplayCodeMessageKey

/**
 * The dialog that asks for the PIN or password an AirPlay receiver wants while a cast to it connects, over
 * whatever is on screen. The person's code goes to [onPair]; Cancel, Back and a tap outside go to [onCancel].
 */
@Composable
fun AndroidPlaybackCastPin(
    sheet: CastStart.CodeSheet,
    onPair: (String) -> Unit,
    onCancel: () -> Unit,
) {
    // The typed code belongs to the kind of code asked for: it stays through a wrong code of that kind, and core's
    // line about the code it refused shows until the person edits it. Kept in memory only: a password never goes
    // into saved state.
    var code by remember(sheet.attempt, sheet.request.code) { mutableStateOf("") }
    // Core asks again once the code it was sent fails, and the sheet may show that request without having shown
    // Pairing… first.
    var editedSinceAsked by remember(sheet) { mutableStateOf(false) }
    AndroidDialog(
        onDismissRequest = onCancel,
        parts =
            castPinDialogParts(
                receiver = sheet.receiver.name,
                request = sheet.request,
                pairing = sheet.pairing,
                code = code,
                editedSinceAsked = editedSinceAsked,
                onCodeChange = {
                    code = it
                    editedSinceAsked = true
                },
                onPair = { onPair(code) },
                onCancel = onCancel,
            ),
        modifier = Modifier.countsLayout("AndroidPlaybackCastPin"),
    )
}

/**
 * The pairing dialog's parts: titled with the [receiver], with the line and field that core's [request] names.
 * The field shows [code]. While [pairing], the field and Pair are off and the dialog shows Pairing….
 * Pair is on once the PIN has all its digits, or the password has any text.
 */
@Composable
fun castPinDialogParts(
    receiver: String,
    request: BridgeAirPlayCodeRequest,
    pairing: Boolean,
    code: String,
    editedSinceAsked: Boolean,
    onCodeChange: (String) -> Unit,
    onPair: () -> Unit,
    onCancel: () -> Unit,
): DialogParts {
    val context = LocalContext.current
    val digits = bridgeAirplayCodeDigits(request.code)?.toInt()
    val canPair = !pairing && bridgeAirplayCodeFits(request.code, code)
    val fieldLine =
        if (editedSinceAsked || pairing) {
            null
        } else {
            bridgeAirplayCodeFieldKey(request)?.let { key ->
                context.coreString(key, digits?.let { mapOf("digits" to it) } ?: emptyMap())
            }
        }
    return DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.cast_pair_with, receiver),
        message = context.coreString(bridgeAirplayCodeMessageKey(request), mapOf("receiver" to receiver)),
        content = {
            // The board sets the field 8 below the message, and Pairing… 32 below the field.
            Column(
                modifier = Modifier.padding(top = ThemeSpace.related),
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.page),
            ) {
                // The field takes the keyboard as the dialog opens, and the field for another kind of code takes it
                // as it replaces the first.
                val focus = key(request.code) { if (!pairing) Modifier.focusOnShow() else Modifier }
                if (digits != null) {
                    AndroidPinField(
                        digits = digits,
                        value = code,
                        onValueChange = onCodeChange,
                        modifier = focus,
                        error = fieldLine,
                        enabled = !pairing,
                    )
                } else {
                    AndroidTextField(
                        value = code,
                        onValueChange = onCodeChange,
                        label = stringResource(R.string.cast_password),
                        modifier = focus,
                        kind = TextFieldKind.SECRET,
                        helper = fieldLine,
                        error = fieldLine != null,
                        enabled = !pairing,
                    )
                }
                if (pairing) {
                    AndroidSpinner(stringResource(R.string.cast_pairing))
                }
            }
        },
        action = DialogAction(stringResource(R.string.cast_pair), onPair, enabled = { canPair }),
        dismiss = DialogAction(stringResource(R.string.cancel), onCancel),
    )
}
