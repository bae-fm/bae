package fm.bae.app.ui.components

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons

/** The item that takes a track out of the list it is in: [label] names the list, and [run] takes it out. */
internal class TrackRemoval(
    @StringRes val label: Int,
    val run: () -> Unit,
)

/**
 * What a track's menu runs: Play when [onPlay] is set (the now-playing track's menu has none), Play next, Add to
 * queue, Add to playlist… when [onAddToPlaylist] is set (the menu offers it), Credits, Go to album when [onGoToAlbum]
 * is set (every list but the album page) and, under a line, [removal] when the list lets the track be taken out (a
 * playlist of the person's own, the queue).
 */
internal data class TrackMenuActions(
    val onPlay: (() -> Unit)?,
    val onPlayNext: () -> Unit,
    val onAddToQueue: () -> Unit,
    val onCredits: () -> Unit,
    val onAddToPlaylist: (() -> Unit)? = null,
    val onGoToAlbum: (() -> Unit)? = null,
    val removal: TrackRemoval? = null,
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
    actions.onPlay?.let { AndroidMenuAction(stringResource(R.string.play), close, it) }
    AndroidMenuAction(stringResource(R.string.play_next), close, actions.onPlayNext)
    AndroidMenuAction(stringResource(R.string.add_to_queue), close, actions.onAddToQueue)
    actions.onAddToPlaylist?.let { AndroidMenuAction(stringResource(R.string.playlist_add_entry), close, it) }
    AndroidMenuAction(stringResource(R.string.track_menu_credits), close, actions.onCredits)
    actions.onGoToAlbum?.let { AndroidMenuAction(stringResource(R.string.track_menu_go_to_album), close, it) }
    actions.removal?.let {
        AndroidMenuDivider()
        AndroidMenuAction(stringResource(it.label), close, it.run)
    }
}
