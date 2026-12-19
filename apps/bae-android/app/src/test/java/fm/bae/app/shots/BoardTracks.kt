package fm.bae.app.shots

import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.LocalMenuDrawnElsewhere
import fm.bae.app.ui.components.TrackMenuCommands
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.navigation.AlbumTarget
import fm.bae.app.ui.navigation.CatalogOpens
import fm.bae.app.ui.tracks.TrackActions

/** What a track menu opens as a shot or a unit test draws it: nothing. */
internal val noCatalogOpens = CatalogOpens(album = {}, work = {}, person = {})

/** A track menu's commands as a shot or a unit test draws them: each does nothing. */
internal val noTrackActions =
    TrackActions(
        onPlayNext = {},
        onAddToQueue = {},
        addToPlaylist = { {} },
        onCredits = {},
        onOpenAlbum = {},
        onPlayRelease = { _, _ -> },
    )

/** The shared items of a track menu as a shot or a unit test draws them: each does nothing. */
internal data class InertTrackCommands(
    override val offersAddToPlaylist: Boolean = true,
    override val offersGoToAlbum: Boolean = true,
) : TrackMenuCommands {
    override fun playNext() = Unit

    override fun addToQueue() = Unit

    override fun credits() = Unit

    override fun addToPlaylist() = Unit

    override fun goToAlbum() = Unit
}

/** A track as the boards list it: its title, the album it is on, which names its artist, and its length. */
internal class BoardTrack(
    val title: String,
    val album: BoardAlbum,
    private val minutes: Int,
    private val seconds: Int,
) {
    val artist: String get() = album.artist
    val durationMs: ULong get() = ((minutes * SECONDS_PER_MINUTE + seconds) * MILLIS_PER_SECOND).toULong()
}

private const val SECONDS_PER_MINUTE = 60
private const val MILLIS_PER_SECOND = 1_000

private val lowTideHours = boardAlbumFacts[0]
private val glassHarbor = boardAlbumFacts[2]
private val paperLanterns = boardAlbumFacts[1]
private val copperSky = boardAlbumFacts[3]
private val smallHours = boardAlbumFacts[7]

/** The tracks of "Late night", in the order the playlist boards list them. */
internal val lateNightTracks =
    listOf(
        BoardTrack("Harbor Lights", lowTideHours, 4, 32),
        BoardTrack("Copper Sky", copperSky, 3, 58),
        BoardTrack("Night Ferry", lowTideHours, 4, 36),
        BoardTrack("Small Hours", smallHours, 6, 10),
        BoardTrack("Paper Lanterns", paperLanterns, 5, 1),
        BoardTrack("Slow Morning", lowTideHours, 10, 22),
        BoardTrack("Harbor Wall", glassHarbor, 3, 12),
        BoardTrack("Lantern Walk", paperLanterns, 2, 58),
        BoardTrack("Copper Wire", copperSky, 3, 40),
        BoardTrack("Last Ferry Home", smallHours, 3, 5),
        BoardTrack("Salt Glass", glassHarbor, 3, 31),
        BoardTrack("Morning Tide", lowTideHours, 3, 15),
    )

/**
 * [content] with the row titled [title] drawn pressed, as the row whose menu the shot draws over it with
 * [TrackRowMenu].
 */
@Composable
internal fun HeldRow(
    title: String,
    content: @Composable () -> Unit,
) = CompositionLocalProvider(LocalMenuDrawnElsewhere provides title, content = content)

/**
 * A track's open menu as the boards draw it, [top] from the top of the screen, or with [above] its foot [top] from
 * the screen's foot: Go to album when [withAlbum], then [removal]. */
@Composable
internal fun BoxScope.TrackRowMenu(
    top: Dp,
    end: Dp = ROW_MENU_END,
    withAlbum: Boolean = true,
    removal: TrackRemoval? = null,
    above: Boolean = false,
) = OpenMenu(top = top, end = end, above = above) {
    AndroidMenuItemStyle {
        TrackMenuItems(
            noTrackActions.menu(
                trackId = "menu-track",
                title = "Track",
                onPlay = {},
                album = AlbumTarget("menu-album").takeIf { withAlbum },
                removal = removal,
            ),
            close = {},
        )
    }
}

/** How far the boards draw a row menu from the screen's right edge. */
private val ROW_MENU_END = 8.dp
