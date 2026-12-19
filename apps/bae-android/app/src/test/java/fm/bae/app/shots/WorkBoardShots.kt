package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.BridgeFixtures
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.library.WorkDetailContent
import fm.bae.app.ui.library.WorkPage
import org.junit.Test
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/**
 * The shots of the work page: at its top, and with its header scrolled under the bar, which then shows the work: half
 * gone at half strength, wholly gone at full strength, and wholly gone under a name too long for the bar.
 */
class WorkBoardShots : BaeBoardShot() {
    /** A recording of a part of the suite, by [artist] on [album], [seconds] long. */
    private data class Recording(
        val part: String,
        val artist: String,
        val album: String,
        val seconds: Int,
    )

    /** The work page with [scrolled] points of it gone, as the boards draw it. */
    @Composable
    private fun Work(
        title: String,
        scrolled: Int,
        menuTop: Dp? = null,
    ) {
        val offset = with(LocalDensity.current) { scrolled.dp.roundToPx() }
        val state = rememberLazyListState(initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = offset)
        val cover = PreviewData.imageRef("Blue Room Sessions")
        val summary = { name: String ->
            BridgeFixtures.workSummary(workId = name, title = name).copy(composerNames = "Ada Lindqvist", representativeCover = cover)
        }
        val detail =
            WorkPage(
                work = summary(title),
                parts = listOf("I. Ebb", "II. Slack Water", "III. Flood").map(summary),
                releases =
                    listOf("Blue Room Sessions" to "CD", "Glass Harbor" to "LP · 2014 reissue").map { (album, name) ->
                        BridgeFixtures.workRelease(releaseId = "$album release", albumId = album, albumTitle = album).copy(
                            name = BridgeReleaseName.Named(name),
                            cover = PreviewData.imageRef(album),
                        )
                    },
                // The page has more recordings than the screen shows, so the list can scroll as far as the boards draw.
                tracks =
                    listOf(
                        Recording("I. Ebb", "Northlight String Quartet", "Blue Room Sessions", 432),
                        Recording("II. Slack Water", "Northlight String Quartet", "Blue Room Sessions", 408),
                        Recording("III. Flood", "Northlight String Quartet", "Blue Room Sessions", 482),
                        Recording("I. Ebb", "Ines Varga Trio", "Glass Harbor", 425),
                        Recording("II. Slack Water", "Ines Varga Trio", "Glass Harbor", 411),
                        Recording("III. Flood", "Ines Varga Trio", "Glass Harbor", 467),
                    ).map { recording ->
                        BridgeListedTrack(
                            trackId = "${recording.artist} ${recording.part}",
                            display =
                                BridgeTrackDisplay(
                                    title = "Low Tide Suite: ${recording.part}",
                                    artistLine = creditLineNamed(recording.artist),
                                    albumId = recording.album,
                                    releaseId = "${recording.album} release",
                                    albumTitle = recording.album,
                                    coverImage = PreviewData.imageRef(recording.album),
                                ),
                            durationClock = PreviewData.durationClock(recording.seconds.toULong() * 1_000uL),
                            durationMs = recording.seconds.toULong() * 1_000uL,
                            rating = BridgeTrackRating.Hidden,
                        )
                    },
                sections = BridgeWorkSections(childWorkCount = 3uL, releaseCount = 2uL, trackCount = 6uL),
            )
        Covers {
            ScreenScene {
                Box {
                    AndroidDetailScreen(
                        onBack = {},
                        backLabel = stringResource(R.string.back_to_library),
                        nowPlayingBar = { Bar(playingLowTideHours) },
                        barSubject = rememberUpdatedState(BarSubject(title, BarPicture.Cover(cover))),
                        listState = state,
                    ) {
                        WorkDetailContent(
                            detail = detail,
                            listState = state,
                            track = noTrackActions,
                            currentTrackId = { null },
                            onSelectWork = {},
                            onSelectAlbum = { _, _ -> },
                        )
                    }
                    menuTop?.let { TrackRowMenu(top = it) }
                }
            }
        }
    }

    @Test
    fun androidLibraryWorkTrackMenu() =
        shot("android.library.work.track-menu") {
            HeldRow("Low Tide Suite: II. Slack Water") { Work("Low Tide Suite", scrolled = 0, menuTop = WORK_TRACK_MENU_TOP) }
        }

    @Test
    fun androidLibraryWork() = shot("android.library.work") { Work("Low Tide Suite", scrolled = 0) }

    @Test
    fun androidLibraryWorkScrolledHalf() = shot("android.library.work.scrolled-half") { Work("Low Tide Suite", scrolled = 40) }

    @Test
    fun androidLibraryWorkScrolled() = shot("android.library.work.scrolled") { Work("Low Tide Suite", scrolled = 80) }

    @Test
    fun androidLibraryWorkScrolledLongName() =
        shot("android.library.work.scrolled-long-name") {
            Work("Low Tide Suite for String Quartet and Harbor Bells", scrolled = 80)
        }
}

/** Where the board draws a recording's open menu, from the top of the screen: above its row, as the row is near the foot. */
private val WORK_TRACK_MENU_TOP = 376.dp
