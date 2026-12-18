package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSize
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.AvatarFace
import fm.bae.app.ui.components.TrackLead
import fm.bae.app.ui.components.TrackListing
import fm.bae.app.ui.components.TrackMark
import fm.bae.app.ui.components.TrackMenuActions
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.components.TrackRowData
import org.junit.Test

/** The component shots of `AndroidTrackRow`, one for each row of its preview. */
class AndroidTrackRowShots : BaeBoardShot() {
    @Test
    fun androidComponentTrackRowResting() = component("android.component.track-row.resting") { Shown(albumPage()) }

    @Test
    fun androidComponentTrackRowCurrent() = component("android.component.track-row.current") { Shown(albumPage(mark = TrackMark.CURRENT)) }

    @Test
    fun androidComponentTrackRowPlaying() = component("android.component.track-row.playing") { Shown(albumPage(mark = TrackMark.PLAYING)) }

    @Test
    fun androidComponentTrackRowCompilation() =
        component("android.component.track-row.compilation") { Shown(albumPage(line = "Mara Quill")) }

    @Test
    fun androidComponentTrackRowPlaylist() = component("android.component.track-row.playlist") { Shown(listed()) }

    @Test
    fun androidComponentTrackRowNoCover() = component("android.component.track-row.no-cover") { Shown(listed(cover = null)) }

    @Test
    fun androidComponentTrackRowDragging() = component("android.component.track-row.dragging") { Shown(listed(), dragging = true) }

    @Test
    fun androidComponentTrackRowQueuePlaying() =
        component("android.component.track-row.queue-playing") {
            Shown(listed(mark = TrackMark.CURRENT))
        }

    @Test
    fun androidComponentTrackRowHistory() =
        component("android.component.track-row.history") {
            Shown(listed(lead = TrackLead.Time("9:41 PM"), who = AvatarFace(initials = "A", picture = null)))
        }

    /** The row held, its menu open under it: layoutlib draws a popup blank, so the menu is drawn on a surface like its own. */
    @Test
    fun androidComponentTrackRowMenu() =
        component("android.component.track-row.menu") {
            Box(modifier = Modifier.fillMaxWidth().height(MENU_BOX_HEIGHT)) {
                Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge)) { Shown(albumPage(), menuOpen = true) }
                OpenMenu(top = ALBUM_ROW_HEIGHT, end = MENU_TRAILING_GAP) {
                    // The album page's menu, whose rows are already on the album.
                    AndroidMenuItemStyle { TrackMenuItems(menu(onAlbumPage = true), close = {}) }
                }
            }
        }

    @Test
    fun androidComponentTrackRowMenuListed() =
        component("android.component.track-row.menu-listed") {
            Box(modifier = Modifier.fillMaxWidth().height(LISTED_MENU_BOX_HEIGHT)) {
                Shown(listed(), menuOpen = true)
                OpenMenu(top = LISTED_ROW_HEIGHT, end = MENU_TRAILING_GAP) {
                    AndroidMenuItemStyle { TrackMenuItems(menu(withRemoval = true), close = {}) }
                }
            }
        }

    /** The menu over the row, as it opens near the screen's foot. */
    @Test
    fun androidComponentTrackRowMenuAbove() =
        component("android.component.track-row.menu-above") {
            Box(modifier = Modifier.fillMaxWidth().height(ABOVE_MENU_BOX_HEIGHT)) {
                Box(modifier = Modifier.align(Alignment.BottomStart)) { Shown(listed(), menuOpen = true) }
                OpenMenu(top = LISTED_ROW_HEIGHT, end = MENU_TRAILING_GAP, above = true) {
                    AndroidMenuItemStyle { TrackMenuItems(menu(withRemoval = true), close = {}) }
                }
            }
        }
}

/** The album page's row is 56dp: its title's line between 16dp above and below. */
private val ALBUM_ROW_HEIGHT = 56.dp

/** A row with a cover is the cover's 48dp between 8dp above and below. */
private val LISTED_ROW_HEIGHT = ThemeSize.rowArtwork + ThemeSpace.related * 2

/** The menu's trailing edge is the pressed layer's: 8dp in from a listed row's edge, and 8dp past a page row's contents. */
private val MENU_TRAILING_GAP = 8.dp

private val MENU_BOX_HEIGHT = 320.dp

private val LISTED_MENU_BOX_HEIGHT = 440.dp

private val ABOVE_MENU_BOX_HEIGHT = 420.dp

private fun albumPage(
    line: String? = null,
    mark: TrackMark = TrackMark.NONE,
) = TrackRowData(
    title = "Low Tide Hours",
    line = line,
    duration = "5:03",
    lead = TrackLead.Position("4", 40.dp),
    mark = mark,
)

private fun listed(
    lead: TrackLead? = null,
    mark: TrackMark = TrackMark.NONE,
    who: AvatarFace? = null,
    cover: String? = "Northbound",
) = TrackRowData(
    title = "Low Tide Hours",
    line = "Mara Quill, Northbound",
    duration = "5:03",
    lead = lead,
    mark = mark,
    listing = TrackListing(cover?.let { PreviewData.imageRef(it) }, who),
)

private fun menu(
    withRemoval: Boolean = false,
    onAlbumPage: Boolean = false,
) = TrackMenuActions(
    onPlay = {},
    commands = InertTrackCommands(offersGoToAlbum = !onAlbumPage),
    removal = if (withRemoval) TrackRemoval(R.string.playlist_remove_entry) {} else null,
)

@Composable
private fun Shown(
    data: TrackRowData,
    dragging: Boolean = false,
    menuOpen: Boolean = false,
) = Covers {
    AndroidTrackRow(
        data = data,
        // An open menu is drawn beside the row by OpenMenu: the real popup is a second root the shots cannot settle.
        menu = if (menuOpen) null else menu(),
        menuOpen = remember { mutableStateOf(menuOpen) },
        onMenuOpenChange = {},
        onClick = {},
        dragging = dragging,
    )
}
