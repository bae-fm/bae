package fm.bae.app.ui.welcome

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.TextFieldKind
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.codeInGroups

/** The fixed wording of a [AndroidWelcomeAddCodeEntering], distinct per code it accepts. */
class PasteDialogText(
    val title: String,
    val instructions: String,
    val label: String,
    val confirmLabel: String,
)

@Composable
fun AndroidWelcomeAddCodeEntering(
    text: PasteDialogText,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var pasteInput by remember { mutableStateOf("") }
    val groupedCode by remember { derivedStateOf { codeInGroups(pasteInput) } }
    val canConfirm by remember { derivedStateOf(structuralEqualityPolicy()) { groupedCode.isNotEmpty() } }
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            pasteCodeParts(
                text,
                { pasteInput },
                { pasteInput = it },
                { canConfirm },
                { onConfirm(groupedCode) },
                onDismiss,
            ),
        modifier = Modifier.countsLayout("AndroidWelcomeAddCodeEntering"),
    )
}

/** What the dialog says and offers with [code] typed in its field; Continue works while [canConfirm] says so. */
@Composable
fun pasteCodeParts(
    text: PasteDialogText,
    code: () -> String,
    onCodeChange: (String) -> Unit,
    canConfirm: () -> Boolean,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = text.title,
        message = text.instructions,
        content = {
            // The dialog is for typing or pasting a code, so it opens in its field with the keyboard up.
            val focus = remember { FocusRequester() }
            AndroidTextField(
                modifier = Modifier.focusRequester(focus),
                value = code(),
                onValueChange = onCodeChange,
                label = text.label,
                kind = TextFieldKind.CODE,
            )
            LaunchedEffect(focus) { focus.requestFocus() }
        },
        action = DialogAction(text.confirmLabel, onConfirm, enabled = canConfirm),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
