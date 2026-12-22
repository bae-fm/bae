package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuAction
import fm.bae.app.ui.components.AndroidMenuDivider
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.name
import fm.bae.app.ui.work.countsLayout

/** What only the playlist's owner can do: change it and delete it. */
class PlaylistOwnerActions(
    val onEdit: () -> Unit,
    val onDelete: () -> Unit,
)

/**
 * The playlist's options, the ⋮ at the end of the page's bar: Shuffle, and for the playlist's owner,
 * after a separator, Edit playlist… and Delete playlist….
 */
@Composable
fun AndroidPlaylistsMenu(
    onShuffle: () -> Unit,
    owner: PlaylistOwnerActions?,
    modifier: Modifier = Modifier,
) {
    val expanded = remember { mutableStateOf(false) }
    Box(modifier = modifier.countsLayout("AndroidPlaylistsMenu")) {
        AndroidIconButton(
            SymbolIcons.MoreVert,
            stringResource(R.string.playlist_options),
            onClick = { expanded.value = true },
        )
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded.value = false }) {
            PlaylistOptionsItems(onShuffle, owner, close = { expanded.value = false })
        }
    }
}

/** The items of [AndroidPlaylistsMenu]'s menu; [close] closes the menu. */
@Composable
fun PlaylistOptionsItems(
    onShuffle: () -> Unit,
    owner: PlaylistOwnerActions?,
    close: () -> Unit,
) {
    AndroidMenuAction(stringResource(R.string.shuffle), close, onShuffle)
    if (owner != null) {
        AndroidMenuDivider()
        AndroidMenuAction(stringResource(R.string.playlist_edit_menu), close, owner.onEdit)
        AndroidMenuAction(stringResource(R.string.playlist_delete_menu), close, owner.onDelete)
    }
}

/**
 * Asks before bae deletes the playlist named [name], and says that bae deletes it from every device and keeps its
 * tracks.
 */
@Composable
fun AndroidPlaylistsDelete(
    name: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = deletePlaylistParts(name, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("AndroidPlaylistsDelete"),
    )
}

/** What the delete confirmation for the playlist named [name] says and offers. */
@Composable
fun deletePlaylistParts(
    name: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.playlist_delete_title, name),
        message = stringResource(R.string.playlist_delete_message),
        action = DialogAction(stringResource(R.string.playlist_delete_confirm), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
