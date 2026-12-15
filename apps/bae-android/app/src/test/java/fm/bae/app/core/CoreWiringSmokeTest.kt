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
import fm.bae.app.RUN_LIBRARY
import fm.bae.app.StartingLibraries
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.twelveDiscTrack
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The four smoke tests of the Android app on the real core, which the host build of the bridge
 * (bae-bridge/build-android-host.sh) runs on a library with the run's fixture: core's reads reach the screen, a write
 * reaches core and its live read shows it, playback's commands and updates reach the bar, and the host's calls create
 * a library that the app opens. Each waits for its result on the screen and counts no work, so the app holds none of
 * core's answers.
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

/** [BaeTestApp] on a device with no library, whose launch has the host create the run's library, which the app then opens. */
class CreatedAtLaunchTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries get() = StartingLibraries.BuiltAtLaunch()
}
