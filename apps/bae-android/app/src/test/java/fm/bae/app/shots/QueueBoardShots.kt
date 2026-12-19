package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.TrackListing
import fm.bae.app.ui.components.TrackMark
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.components.TrackRowData
import fm.bae.app.ui.navigation.AlbumTarget
import fm.bae.app.ui.playback.AndroidQueueSection
import fm.bae.app.ui.playback.UpcomingFailure
import org.junit.Test

/** The shots of the android.playback.queue boards: the Queue sheet over the albums library screen. */
class QueueBoardShots : BaeBoardShot() {
    /** The queue: the playing track, Up next with two tracks, and Playing from with three. */
    @Test
    fun androidPlaybackQueue() = shot("android.playback.queue") { QueueOverLibrary(upNext = true) }

    /** The queue's context tail failed to read: Playing from shows two tracks and a notice with Retry. */
    @Test
    fun androidPlaybackQueueFailed() = shot("android.playback.queue.failed") { QueueOverLibrary(upNext = false, tailFailed = true) }

    /** The menu of the first Up next track open: Play, Play next, Add to queue, Add to playlist…, Credits, Go to album and Remove from queue. */
    @Test
    fun androidPlaybackQueueTrackMenu() =
        shot("android.playback.queue.track-menu") {
            QueueOverLibrary(upNext = true, heldRow = "Margins") {
                TrackRowMenu(
                    top = QUEUE_TRACK_MENU_TOP,
                    end = ThemeSpace.related,
                    removal = TrackRemoval(R.string.track_menu_remove_from_queue) {},
                )
            }
        }
}

private val QUEUE_TRACK_MENU_TOP = 396.dp

private fun row(
    title: String,
    album: String,
    duration: String,
    mark: TrackMark = TrackMark.NONE,
) = TrackRowData(
    title = title,
    line = "Mara Quill, $album",
    duration = duration,
    mark = mark,
    listing = TrackListing(PreviewData.imageRef(album)),
)

/** The menu a long press opens on a row of the queue. */
private val rowMenu = noTrackActions.menu(trackId = "menu-track", title = "Track", onPlay = {}, album = AlbumTarget("menu-album"))

/** Up next's first row, drawn pressed when [heldRow] names it. Playing from holds another track of the same title. */
@Composable
private fun UpNextFirst(heldRow: String?) {
    val shown: @Composable () -> Unit = { AndroidTrackRow(row("Margins", "Northbound", "4:55"), menu = rowMenu) }
    if (heldRow == null) shown() else HeldRow(heldRow, shown)
}

/** The Queue sheet, [top] 100 points from the screen's top, over the library with the bar playing. */
@Composable
private fun QueueOverLibrary(
    upNext: Boolean,
    tailFailed: Boolean = false,
    heldRow: String? = null,
    overlay: @Composable androidx.compose.foundation.layout.BoxScope.() -> Unit = {},
) = ScreenScene {
    Box(modifier = Modifier.fillMaxSize()) {
        PlayingLibraryScreen()
        SheetOverScrim(AndroidSheetHeading(stringResource(R.string.queue)), top = 100.dp) {
            Covers {
                // The app's QueueScreen is a lazy list, which gives the failed tail's notice no height to fill.
                LazyColumn(modifier = Modifier.fillMaxWidth()) {
                    item {
                        AndroidEyebrow(
                            text = stringResource(R.string.queue_section_now_playing),
                            spaceAbove = 0.dp,
                            modifier =
                                Modifier.padding(
                                    start = ThemeSpace.edge,
                                    top = ThemeSpace.related,
                                    end = ThemeSpace.edge,
                                    bottom = ThemeSpace.inline,
                                ),
                        )
                        AndroidTrackRow(row("Low Tide Hours", "Low Tide Hours", "5:03", TrackMark.CURRENT), menu = rowMenu)
                        if (upNext) {
                            AndroidQueueSection(
                                title = stringResource(R.string.queue_section_up_next),
                                clearDescription = stringResource(R.string.queue_clear_up_next),
                                onClear = {},
                            )
                            UpNextFirst(heldRow)
                            AndroidTrackRow(row("Night Ferry", "Driftwood", "4:36"), menu = rowMenu)
                        }
                        AndroidQueueSection(
                            title = stringResource(R.string.queue_section_playing_from),
                            clearDescription = stringResource(R.string.queue_clear_playing_from),
                            onClear = {},
                            shuffled = false,
                            onShuffle = {},
                        )
                        AndroidTrackRow(row("Tin Roof", "Low Tide Hours", "5:41"), menu = rowMenu)
                        AndroidTrackRow(row("Margins", "Low Tide Hours", "4:55"), menu = rowMenu)
                    }
                    item {
                        if (tailFailed) {
                            UpcomingFailure(DisplayError("Could not read the rest of the queue", "QueueReadFailed", true), onRetry = {})
                        } else {
                            AndroidTrackRow(row("Weather Report Card", "Low Tide Hours", "4:36"), menu = rowMenu)
                        }
                    }
                }
            }
        }
        Box(modifier = Modifier.fillMaxSize()) { overlay() }
    }
}
