package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import org.junit.Test

/** The component shots of `AndroidDialog`, one for each row of its preview. */
class AndroidDialogShots : BaeBoardShot() {
    /** The dialog's window isn't drawn in a test: its words and buttons are, on the surface a dialog has. */
    @Test
    fun androidComponentDialogDefault() =
        component("android.component.dialog.default") {
            RemoveDialog("The library will remain in the cloud and on your other devices.")
        }

    @Test
    fun androidComponentDialogOnAComputerRemove() =
        component("android.component.dialog.on-a-computer-remove") {
            RemoveDialog(stringResource(R.string.settings_remove_library_on_computer, KeptLibrary.COMPUTER))
        }

    @Test
    fun androidComponentDialogOnAComputerRemoveNoAnswer() =
        component("android.component.dialog.on-a-computer-remove-no-answer") {
            RemoveDialog(stringResource(R.string.settings_remove_library_computer_away, KeptLibrary.COMPUTER))
        }
}

/** The dialog that asks before a library leaves this device, saying [message]. */
@Composable
private fun RemoveDialog(message: String) =
    DialogInCell(
        DialogParts(
            title = "Remove library from this device?",
            message = message,
            dismiss = DialogAction("Cancel", {}),
            action = DialogAction("Remove", {}),
            width = WIDE_DIALOG_WIDTH,
        ),
    )
