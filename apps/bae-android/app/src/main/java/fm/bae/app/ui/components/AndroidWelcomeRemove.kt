package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LibraryHome
import fm.bae.app.title
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge.BridgeLibraryState

/** What ending a library loses, for the person to confirm. */
sealed interface RemovalLoss {
    /**
     * What core found as it opened the library: whether this device holds changes it hasn't sent, and the name of the
     * computer that keeps the library when that computer does not answer. The removal then doesn't leave the library
     * through it.
     */
    data class Counted(
        val holdsUnsent: Boolean,
        val computerAway: String? = null,
    ) : RemovalLoss

    /** A library that can't open isn't opened to count, so what it loses is unknown. */
    data object Uncounted : RemovalLoss
}

/**
 * The confirmation for ending [library]: what ending it does, led by a warning
 * when this device holds changes it hasn't sent. Cancel changes nothing.
 */
@Composable
fun AndroidWelcomeRemove(
    library: BridgeLibrary,
    loss: RemovalLoss,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = removeLibraryParts(library, loss, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("AndroidWelcomeRemove"),
    )
}

/**
 * What the confirmation for ending [library] says and offers: the title naming it, then the warning when
 * its [loss] is unsent changes, then what ending it does, with Cancel and the ending's button.
 */
@Composable
fun removeLibraryParts(
    library: BridgeLibrary,
    loss: RemovalLoss,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val words = removalWords(library, loss)
    return DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = words.title,
        message = words.lead,
        content = words.rest,
        // Removing loses nothing, so it is the accent action.
        action = DialogAction(stringResource(R.string.settings_remove), onConfirm),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
}

/** The confirmation's title, the sentence set under it, and whatever follows. */
private class RemovalWords(
    val title: String,
    val lead: String?,
    val rest: @Composable (() -> Unit)?,
)

@Composable
private fun removalWords(
    library: BridgeLibrary,
    loss: RemovalLoss,
): RemovalWords {
    val title = stringResource(R.string.library_remove_confirm_title, library.title())
    return when (loss) {
        // Its storage can't be read, so the words name no place.
        RemovalLoss.Uncounted -> {
            RemovalWords(title, stringResource(R.string.removal_uncounted_body), rest = null)
        }

        is RemovalLoss.Counted -> {
            val message = whereItRemains(library, loss.computerAway)
            if (loss.holdsUnsent) {
                RemovalWords(title, null) {
                    Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
                        AndroidNotice(
                            title = stringResource(R.string.library_unsent_changes_lost),
                            advice = null,
                            error = null,
                            tone = StatusTone.WARNING,
                            look = NoticeLook.QUIET,
                        )
                        Text(message, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            } else {
                RemovalWords(title, message, null)
            }
        }
    }
}

/** Where the library stays once this device removes it, or that [computerAway] can't hear that it left. */
@Composable
private fun whereItRemains(
    library: BridgeLibrary,
    computerAway: String?,
): String {
    if (computerAway != null) return stringResource(R.string.settings_remove_library_computer_away, computerAway)
    val storage = (library.state as? BridgeLibraryState.Openable)?.storage
    return when (val home = LibraryHome.of(storage)) {
        LibraryHome.Cloud -> stringResource(R.string.settings_remove_library_confirm_body)
        is LibraryHome.Computer -> stringResource(R.string.settings_remove_library_on_computer, home.name)
    }
}
