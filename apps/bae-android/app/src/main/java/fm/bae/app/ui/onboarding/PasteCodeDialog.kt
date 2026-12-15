package fm.bae.app.ui.onboarding

import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.TextFieldKind
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.codeInGroups

/** The fixed wording of a [PasteCodeDialog], distinct per code it accepts. */
class PasteDialogText(
    val title: String,
    val instructions: String,
    val label: String,
    val confirmLabel: String,
)

@Composable
fun PasteCodeDialog(
    text: PasteDialogText,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var pasteInput by remember { mutableStateOf("") }
    val groupedCode by remember { derivedStateOf { codeInGroups(pasteInput) } }
    val canConfirm by remember { derivedStateOf(structuralEqualityPolicy()) { groupedCode.isNotEmpty() } }
    AndroidDialog(
        width = WIDE_DIALOG_WIDTH,
        onDismissRequest = onDismiss,
        title = text.title,
        message = text.instructions,
        content = {
            AndroidTextField(
                value = pasteInput,
                onValueChange = { pasteInput = it },
                label = text.label,
                kind = TextFieldKind.CODE,
            )
        },
        action =
            DialogAction(
                text.confirmLabel,
                { onConfirm(groupedCode) },
                enabled = { canConfirm },
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        modifier = Modifier.countsLayout("PasteCodeDialog"),
    )
}
