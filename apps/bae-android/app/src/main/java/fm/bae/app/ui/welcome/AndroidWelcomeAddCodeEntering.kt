package fm.bae.app.ui.welcome

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import fm.bae.app.ui.appearance.ThemeSpace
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

/** A [code] that got no answer from the computer that keeps its library, and what Try again does with it. */
class UnansweredEntry(
    val code: String,
    val onTryAgain: () -> Unit,
)

/**
 * Asks for a code. With [unanswered], a code the computer that keeps its library did not answer, the field opens with
 * that code and says so, and the button tries it again until the person changes the code.
 */
@Composable
fun AndroidWelcomeAddCodeEntering(
    text: PasteDialogText,
    unanswered: UnansweredEntry?,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var pasteInput by remember { mutableStateOf(unanswered?.code.orEmpty()) }
    val groupedCode by remember { derivedStateOf { codeInGroups(pasteInput) } }
    val isUnanswered by remember {
        derivedStateOf { unanswered != null && groupedCode == codeInGroups(unanswered.code) }
    }
    val canConfirm by remember { derivedStateOf(structuralEqualityPolicy()) { groupedCode.isNotEmpty() } }
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            pasteCodeParts(
                text,
                { pasteInput },
                { pasteInput = it },
                { canConfirm },
                { if (unanswered != null && isUnanswered) unanswered.onTryAgain() else onConfirm(groupedCode) },
                onDismiss,
                unanswered = isUnanswered,
            ),
        modifier = Modifier.countsLayout("AndroidWelcomeAddCodeEntering"),
    )
}

/**
 * What the dialog says and offers with [code] typed in its field; Continue works while [canConfirm] says so. Once the
 * computer that keeps the code's library gave no answer, [unanswered], the dialog says so and offers Try again.
 */
@Composable
fun pasteCodeParts(
    text: PasteDialogText,
    code: () -> String,
    onCodeChange: (String) -> Unit,
    canConfirm: () -> Boolean,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    unanswered: Boolean = false,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = text.title,
        message = text.instructions,
        content = {
            // The dialog is for typing or pasting a code, so it opens in its field with the keyboard up.
            val focus = remember { FocusRequester() }
            Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.edge)) {
                AndroidTextField(
                    modifier = Modifier.focusRequester(focus),
                    value = code(),
                    onValueChange = onCodeChange,
                    label = text.label,
                    kind = TextFieldKind.CODE,
                )
                if (unanswered) KeepingComputerAway(keepsTrying = false)
            }
            // A code to try again needs no typing, so it opens with the keyboard down.
            LaunchedEffect(focus) { if (!unanswered) focus.requestFocus() }
        },
        action =
            DialogAction(
                if (unanswered) stringResource(R.string.try_again) else text.confirmLabel,
                onConfirm,
                enabled = canConfirm,
            ),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
