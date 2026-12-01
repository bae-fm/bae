package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons

/**
 * What a track's menu runs: Play next, Add to queue, then Add to playlist… when [onAddToPlaylist] is set (the menu
 * offers it), Credits when [onCredits] is set, and Remove from playlist when [onRemove] is set (a track in a playlist
 * of the person's own).
 */
internal data class TrackMenuActions(
    val onPlayNext: () -> Unit,
    val onAddToQueue: () -> Unit,
    val onAddToPlaylist: (() -> Unit)? = null,
    val onCredits: (() -> Unit)? = null,
    val onRemove: (() -> Unit)? = null,
)

/**
 * A track's options button and its menu ([actions]). Screen readers name the button for the track's [title], so
 * each row's button has a name of its own.
 */
@Composable
internal fun TrackOptionsMenu(
    title: String,
    actions: TrackMenuActions,
) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        AndroidIconButton(
            icon = SymbolIcons.MoreVert,
            contentDescription = stringResource(R.string.track_options, title),
            onClick = { expanded = true },
            tone = IconTone.MUTED,
        )
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            TrackMenuItems(actions, close = { expanded = false })
        }
    }
}

/** The menu's items, also drawn by the shots that show an open menu. */
@Composable
internal fun TrackMenuItems(
    actions: TrackMenuActions,
    close: () -> Unit,
) {
    AndroidMenuAction(stringResource(R.string.play_next), close, actions.onPlayNext)
    AndroidMenuAction(stringResource(R.string.add_to_queue), close, actions.onAddToQueue)
    actions.onAddToPlaylist?.let { AndroidMenuAction(stringResource(R.string.playlist_add_entry), close, it) }
    actions.onCredits?.let { AndroidMenuAction(stringResource(R.string.track_menu_credits), close, it) }
    actions.onRemove?.let { AndroidMenuAction(stringResource(R.string.playlist_remove_entry), close, it) }
}
