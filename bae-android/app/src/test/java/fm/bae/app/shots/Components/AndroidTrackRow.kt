package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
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
    fun androidComponentTrackRowDragging() = component("android.component.track-row.dragging") { Shown(listed(), dragging = true) }

    @Test
    fun androidComponentTrackRowQueue() = component("android.component.track-row.queue") { Shown(listed(), handle = true) }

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

    /** The row's menu open under its ⋮, its items drawn on a surface like the menu's own: layoutlib draws a popup blank. */
    @Test
    fun androidComponentTrackRowMenu() =
        component("android.component.track-row.menu") {
            Box(modifier = Modifier.fillMaxWidth().height(MENU_ROW_HEIGHT)) {
                Shown(listed())
                OpenMenu(top = MENU_TOP, end = ThemeSpace.related) {
                    AndroidMenuItemStyle { TrackMenuItems(menu(withRemoval = true), close = {}) }
                }
            }
        }
}

private val MENU_ROW_HEIGHT = 340.dp

private val MENU_TOP = 56.dp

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
) = TrackRowData(
    title = "Low Tide Hours",
    line = "Mara Quill, Northbound",
    duration = "5:03",
    lead = lead,
    mark = mark,
    listing = TrackListing(PreviewData.imageRef("Northbound"), who),
)

private fun menu(withRemoval: Boolean = false) =
    TrackMenuActions(
        onPlay = {},
        onPlayNext = {},
        onAddToQueue = {},
        onCredits = {},
        onAddToPlaylist = {},
        onGoToAlbum = {},
        removal = if (withRemoval) TrackRemoval(R.string.playlist_remove_entry) {} else null,
    )

@Composable
private fun Shown(
    data: TrackRowData,
    dragging: Boolean = false,
    handle: Boolean = false,
) = Covers {
    AndroidTrackShown(
        data = data,
        menu = menu(),
        onClick = {},
        dragging = dragging,
        handle = if (handle) Modifier else null,
    )
}
