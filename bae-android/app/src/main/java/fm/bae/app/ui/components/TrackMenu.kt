package fm.bae.app.ui.components

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import fm.bae.app.R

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
 * The menu's actions as the screen reader offers them on a track's row, where a long press opens the menu: TalkBack
 * lists each action by its words, so a person who cannot long press runs one without opening the menu.
 */
@Composable
internal fun Modifier.menuActionsForScreenReaders(actions: TrackMenuActions): Modifier {
    val named =
        listOfNotNull(
            actions.onPlay?.let { stringResource(R.string.play) to it },
            stringResource(R.string.play_next) to actions.onPlayNext,
            stringResource(R.string.add_to_queue) to actions.onAddToQueue,
            actions.onAddToPlaylist?.let { stringResource(R.string.playlist_add_entry) to it },
            stringResource(R.string.track_menu_credits) to actions.onCredits,
            actions.onGoToAlbum?.let { stringResource(R.string.track_menu_go_to_album) to it },
            actions.removal?.let { stringResource(it.label) to it.run },
        )
    return semantics {
        customActions =
            named.map { (label, run) ->
                CustomAccessibilityAction(label) {
                    run()
                    true
                }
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
