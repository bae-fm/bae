package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.QueueCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with a track's menu on the album's page, in the app's own activity over a fake core that
 * records each play and queue call. [AddToPlaylistInteractionTest] tests the menu's Add to playlist….
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumTrackMenuInteractionTest : InteractionOnFake() {
    private val track = twelveDiscTrack(1, 2)
    private val trackId = RunLibrary.trackId(1, 2)

    @Before
    fun openTheAlbumsPage() = openAlbum()

    private fun longPressTheTrack() {
        compose.onNode(trackRow(track)).performTouchInput { longClick() }
        compose.waitForIdle()
    }

    @Test
    fun aLongPressOnATrackOpensItsMenu() =
        perform(
            Interaction.OPEN_TRACK_MENU,
            action = { longPressTheTrack() },
            shows = {
                compose.onNodeWithText("Play next").assertIsDisplayed()
                compose.onNodeWithText("Add to queue").assertIsDisplayed()
                compose.onNodeWithText("Credits").assertIsDisplayed()
            },
        )

    @Test
    fun playInTheMenuPlaysTheTrack() {
        longPressTheTrack()
        perform(
            Interaction.PLAY_TRACK_FROM_MENU,
            // The page's head has a Play button too, which comes before the menu's item.
            action = { compose.onAllNodesWithText("Play")[1].performClick() },
            shows = { compose.waitUntilTheBarPlays(track) },
        )
        assertEquals(listOf(Triple(RunLibrary.RELEASE_ID, trackId, false)), handle.playback.playReleaseCalls)
    }

    @Test
    fun playNextInTheMenuQueuesTheTrack() {
        longPressTheTrack()
        perform(
            Interaction.PLAY_TRACK_NEXT,
            action = { compose.onNodeWithText("Play next").performClick() },
            shows = { compose.waitForText("Added 1 track to queue") },
        )
        assertEquals(listOf(QueueCall.AddNext(listOf(trackId))), handle.playback.queueCalls)
    }

    @Test
    fun addToQueueInTheMenuQueuesTheTrack() {
        longPressTheTrack()
        perform(
            Interaction.ADD_TRACK_TO_QUEUE,
            action = { compose.onNodeWithText("Add to queue").performClick() },
            shows = { compose.waitForText("Added 1 track to queue") },
        )
        assertEquals(listOf(QueueCall.AddToQueue(listOf(trackId))), handle.playback.queueCalls)
    }

    @Test
    fun creditsInTheMenuOpensTheTracksCredits() {
        longPressTheTrack()
        perform(
            Interaction.OPEN_TRACK_CREDITS,
            action = { compose.onNodeWithText("Credits").performClick() },
            shows = {
                compose.onNodeWithText("Credits").assertDoesNotExist()
                // The sheet's heading names the track, as its row on the page does.
                compose.onAllNodesWithText(track).assertCountEquals(2)
            },
        )
    }
}
