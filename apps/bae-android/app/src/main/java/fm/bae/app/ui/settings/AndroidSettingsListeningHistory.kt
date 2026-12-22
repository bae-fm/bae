package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidRadio
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeHistorySharing

/** Who sees what this person plays, as a choice of radio rows. */
@Composable
internal fun AndroidSettingsListeningHistory(
    current: BridgeHistorySharing,
    onChoose: (BridgeHistorySharing) -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = listeningHistoryParts(current = current, onChoose = onChoose, onDismiss = onDismiss),
        modifier = Modifier.countsLayout("AndroidSettingsListeningHistory"),
    )
}

@Composable
fun listeningHistoryParts(
    current: BridgeHistorySharing,
    onChoose: (BridgeHistorySharing) -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.settings_history),
        content = {
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge)) {
                BridgeHistorySharing.entries.forEach { choice ->
                    AndroidRadio(
                        label = stringResource(choice.labelRes()),
                        checked = choice == current,
                        onClick = { onChoose(choice) },
                    )
                }
                Text(
                    stringResource(R.string.settings_history_note),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
