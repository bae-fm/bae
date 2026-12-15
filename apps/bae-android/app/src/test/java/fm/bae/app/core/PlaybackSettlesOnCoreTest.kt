package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * A play, a pause and a resume are each on the now-playing bar once the app settles, over the real core. Playback
 * writes what it does after the call that asked for it has returned, so the compose rule's idle wait finds the change
 * only through core's count of undelivered changes.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class PlaybackSettlesOnCoreTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Before
    fun openTheAlbum() {
        compose.startOnTheLibrary()
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
    }

    @Test
    fun aPlayIsOnTheBarOnceTheAppSettles() {
        val counter = compose.counting { compose.onNodeWithText(FIRST_TRACK).performClick() }

        // The fixture's tracks are a second long, so playback may have moved on to a later one.
        compose.onNode(hasContentDescription("Now playing, $TWELVE_DISC_ALBUM Track", substring = true)).assertIsDisplayed()
        compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
        assertWithinBudget(Interaction.PLAY_ALBUM_TRACK, counter)
    }

    @Test
    fun aPauseIsOnTheBarOnceTheAppSettles() {
        playTheFirstTrack()

        val counter = compose.counting { compose.onNodeWithContentDescription("Pause").performClick() }

        compose.onNodeWithContentDescription("Play").assertIsDisplayed()
        assertWithinBudget(Interaction.PAUSE_PLAYBACK, counter)
    }

    @Test
    fun aResumeIsOnTheBarOnceTheAppSettles() {
        playTheFirstTrack()
        compose.onNodeWithContentDescription("Pause").performClick()
        compose.waitForIdle()
        compose.awaitSync()

        val counter = compose.counting { compose.onNodeWithContentDescription("Play").performClick() }

        compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
        assertWithinBudget(Interaction.RESUME_PLAYBACK, counter)
    }

    /** Plays the album's first track from its page, and returns to the library. */
    private fun playTheFirstTrack() {
        compose.onNodeWithText(FIRST_TRACK).performClick()
        compose.waitForIdle()
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
        compose.awaitThePlaySynced()
    }

    private companion object {
        const val FIRST_TRACK = "$TWELVE_DISC_ALBUM Track 1-01"
    }
}
