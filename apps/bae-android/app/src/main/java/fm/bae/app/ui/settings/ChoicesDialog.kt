package fm.bae.app.ui.settings

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidRadio
import fm.bae.app.ui.components.DialogAction

/**
 * The dialog of [choices] under [title] while [open] is true, the [selected] one checked; a choice closes it and
 * goes to [onSelect]. It reads [open] itself, so the row that opens it runs again only when its own values change.
 */
@Composable
internal fun <T> ChoicesDialog(
    open: MutableState<Boolean>,
    title: String,
    choices: List<T>,
    selected: T,
    label: @Composable (T) -> String,
    onSelect: (T) -> Unit,
) {
    if (!open.value) return
    AndroidDialog(
        onDismissRequest = { open.value = false },
        title = title,
        content = {
            Column(modifier = Modifier.selectableGroup()) {
                choices.forEach { choice ->
                    AndroidRadio(
                        label = label(choice),
                        checked = choice == selected,
                        onClick = {
                            open.value = false
                            onSelect(choice)
                        },
                    )
                }
            }
        },
        dismiss = DialogAction(stringResource(R.string.cancel), { open.value = false }),
    )
}
