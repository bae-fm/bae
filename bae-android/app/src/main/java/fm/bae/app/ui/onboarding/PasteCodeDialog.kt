package fm.bae.app.ui.onboarding

import androidx.compose.runtime.Composable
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
    pasteInput: String,
    onInputChange: (String) -> Unit,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val groupedCode = codeInGroups(pasteInput)
    AndroidDialog(
        width = WIDE_DIALOG_WIDTH,
        onDismissRequest = onDismiss,
        title = text.title,
        message = text.instructions,
        content = {
            AndroidTextField(
                value = pasteInput,
                onValueChange = onInputChange,
                label = text.label,
                kind = TextFieldKind.CODE,
            )
        },
        action =
            DialogAction(
                text.confirmLabel,
                { onConfirm(groupedCode) },
                enabled = groupedCode.isNotEmpty(),
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        modifier = Modifier.countsLayout("PasteCodeDialog"),
    )
}
