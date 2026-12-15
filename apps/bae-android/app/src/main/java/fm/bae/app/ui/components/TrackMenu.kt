package fm.bae.app.ui.components

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import fm.bae.app.R

/** The item that takes a track out of the list it is in: [label] names the list, and [run] takes it out. */
data class TrackRemoval(
    @StringRes val label: Int,
    val run: () -> Unit,
)

/**
 * What the items every track menu shares do to the track the menu is of. An implementation is a data class, so two
 * menus of the same track in the same state are equal. [Stable] tells Compose to compare them by that equality, so
 * the row that shows one skips.
 */
@Stable
interface TrackMenuCommands {
    fun playNext()

    fun addToQueue()

    fun credits()

    /** Whether the menu offers Add to playlist…. */
    val offersAddToPlaylist: Boolean

    fun addToPlaylist()

    /** Whether the menu offers Go to album, which every list but the album page does. */
    val offersGoToAlbum: Boolean

    fun goToAlbum()
}

/**
 * What a track's menu runs: Play when [onPlay] is set (the now-playing track's menu has none), Play next, Add to
 * queue, Add to playlist… when [commands] offers it, Credits, Go to album when [commands] offers it (every list but
 * the album page) and, under a line, [removal] when the list lets the track be taken out (a playlist of the person's
 * own, the queue).
 */
data class TrackMenuActions(
    val onPlay: (() -> Unit)?,
    val commands: TrackMenuCommands,
    val removal: TrackRemoval? = null,
)

/** One action of a track's menu: [label] names it and [run] does it; the [removal] one is drawn under a line. */
internal class TrackMenuEntry(
    @StringRes val label: Int,
    val run: () -> Unit,
    val underLine: Boolean = false,
)

/** The menu's actions in the order the menu lists them, which the menu and the screen reader both read. */
internal fun TrackMenuActions.entries(): List<TrackMenuEntry> =
    listOfNotNull(
        onPlay?.let { TrackMenuEntry(R.string.play, it) },
        TrackMenuEntry(R.string.play_next, commands::playNext),
        TrackMenuEntry(R.string.add_to_queue, commands::addToQueue),
        TrackMenuEntry(R.string.playlist_add_entry, commands::addToPlaylist).takeIf { commands.offersAddToPlaylist },
        TrackMenuEntry(R.string.track_menu_credits, commands::credits),
        TrackMenuEntry(R.string.track_menu_go_to_album, commands::goToAlbum).takeIf { commands.offersGoToAlbum },
        removal?.let { TrackMenuEntry(it.label, it.run, underLine = true) },
    )

/**
 * The menu's actions as the screen reader offers them on a track's row, where a long press opens the menu: TalkBack
 * lists each action by its words, so a person who cannot long press runs one without opening the menu.
 */
@Composable
internal fun Modifier.menuActionsForScreenReaders(actions: TrackMenuActions): Modifier {
    val named = actions.entries().map { stringResource(it.label) to it.run }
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
fun TrackMenuItems(
    actions: TrackMenuActions,
    close: () -> Unit,
) {
    actions.entries().forEach {
        if (it.underLine) AndroidMenuDivider()
        AndroidMenuAction(stringResource(it.label), close, it.run)
    }
}
