package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.FakePlayer
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * A play, a pause and a resume are each on the now-playing bar once the app settles, over a fake core that answers
 * the play with the playing track and each pause and resume with the player's new state.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class PlaybackBarInteractionTest : InteractionOnFake() {
    private val player get() = handle.playback as FakePlayer

    @Before
    fun openTheAlbum() {
        openLibrary()
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
    }

    @Test
    fun aPlayIsOnTheBarOnceTheAppSettles() {
        perform(
            Interaction.PLAY_ALBUM_TRACK,
            action = { compose.onNodeWithText(FIRST_TRACK).performClick() },
            shows = {
                compose.onNode(hasContentDescription("Now playing, $FIRST_TRACK", substring = true)).assertIsDisplayed()
                compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
            },
        )
        assertEquals(listOf(Triple(RunLibrary.RELEASE_ID, RunLibrary.trackId(1, 1), false)), player.playReleaseCalls)
    }

    @Test
    fun aPauseIsOnTheBarOnceTheAppSettles() {
        playTheFirstTrack()

        perform(
            Interaction.PAUSE_PLAYBACK,
            action = { compose.onNodeWithContentDescription("Pause").performClick() },
            shows = { compose.onNodeWithContentDescription("Play").assertIsDisplayed() },
        )
        assertEquals(1, player.pauseCount)
    }

    @Test
    fun aResumeIsOnTheBarOnceTheAppSettles() {
        playTheFirstTrack()
        compose.onNodeWithContentDescription("Pause").performClick()
        compose.waitForIdle()

        perform(
            Interaction.RESUME_PLAYBACK,
            action = { compose.onNodeWithContentDescription("Play").performClick() },
            shows = { compose.onNodeWithContentDescription("Pause").assertIsDisplayed() },
        )
        assertEquals(1, player.resumeCount)
    }

    /** Plays the album's first track from its page, and returns to the library. */
    private fun playTheFirstTrack() {
        compose.onNodeWithText(FIRST_TRACK).performClick()
        compose.waitForIdle()
        goBack()
    }

    private companion object {
        const val FIRST_TRACK = "$TWELVE_DISC_ALBUM Track 1-01"
    }
}
