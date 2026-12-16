package fm.bae.app.core

import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.CreatedAtLaunchTestApp
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.twelveDiscTrack
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * These tests run the Android app on the real core with one album and one track. They check that the grid shows
 * core's reads, core's live read shows a rating after a write, the playback bar shows the track that starts, and
 * the host creates a library that the app opens. Each test waits for its result on the screen and counts no work.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class CoreWiringSmokeTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theGridShowsTheAlbumsCoreReads() {
        compose.waitUntilShown(TWELVE_DISC_ALBUM)
    }

    @Test
    fun aRatingChosenOnTheAlbumsPageShowsThereFromCoresLiveRead() {
        compose.openTheAlbum()
        compose.onNodeWithContentDescription("Album options").performClick()
        compose.waitUntilShows(hasText("Rate"))
        compose.onNodeWithText("Rate").performClick()
        val fourStars = hasContentDescription("4 of 5 stars")
        compose.waitUntilShows(fourStars and hasClickAction())
        compose.onNode(fourStars and hasClickAction()).performClick()
        compose.waitUntilGone(hasText("Clear rating"))
        compose.waitUntilShows(fourStars)
    }

    @Test
    fun playOnTheAlbumsPageShowsTheTrackInTheNowPlayingBar() {
        compose.openTheAlbum()
        // The run's tracks last a second, so the first track stays current only while it repeats.
        compose.repeatThePlayingTrack()
        compose.onNodeWithText("Play").performClick()
        compose.waitUntilTheBarPlays(twelveDiscTrack(1, 1))
    }

    @Test
    @Config(application = CreatedAtLaunchTestApp::class)
    fun aDeviceWithNoLibraryGetsOneFromTheHostAndOpensIt() {
        compose.waitUntilShown(TWELVE_DISC_ALBUM)
        compose.openLibraries()
        compose.waitUntilShown(RUN_LIBRARY)
    }

    /** Opens the album's page from its card in the grid, and waits until the page shows its Play button. */
    private fun InAppRule.openTheAlbum() {
        waitUntilShown(TWELVE_DISC_ALBUM)
        onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        waitUntilShows(hasText("Play"))
    }
}
