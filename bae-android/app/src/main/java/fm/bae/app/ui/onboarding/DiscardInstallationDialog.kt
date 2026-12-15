package fm.bae.app.ui.onboarding

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeLibrary

/**
 * The confirmation to discard an unfinished join this phone can't read: it
 * leaves this phone, and the library in the cloud stays as it is. Cancel
 * changes nothing.
 */
@Composable
fun DiscardInstallationDialog(
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = discardInstallationParts(onConfirm, onDismiss),
        modifier = Modifier.countsLayout("DiscardInstallationDialog"),
    )
}

/** What the confirmation to discard an unreadable unfinished join says and offers. */
@Composable
private fun discardInstallationParts(
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.onboarding_discard_join_title),
        message = stringResource(R.string.onboarding_discard_join_message),
        action = DialogAction(stringResource(R.string.onboarding_discard_join_confirm), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )

/**
 * The welcome's list of this device's libraries over [model], which opens one
 * with [onOpen], and lists [flow]'s unreadable unfinished join among them, to
 * discard after the person confirms.
 */
internal fun welcomeLibrariesView(
    model: WelcomeLibraries,
    flow: OnboardingFlow,
    onOpen: (BridgeLibrary) -> Unit,
): WelcomeLibrariesView {
    return WelcomeLibrariesView(
        listed = {
            (model.list as? WelcomeLibrariesList.Loaded)?.libraries?.isNotEmpty() == true ||
                flow.unreadable.libraryId != null
        },
    ) { onAdd ->
        AndroidWelcomeLibrariesContainer(
            model,
            onOpen = onOpen,
            onAdd = onAdd,
            unreadableInstallation = flow.unreadable.libraryId,
            onDiscardInstallation = flow.unreadable::ask,
        )
        flow.unreadable.asking?.let { libraryId ->
            DiscardInstallationDialog(
                onConfirm = { flow.unreadable.discard(libraryId) },
                onDismiss = flow.unreadable::dismiss,
            )
        }
    }
}
