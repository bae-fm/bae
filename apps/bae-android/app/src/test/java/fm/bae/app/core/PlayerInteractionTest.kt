package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.FakePlayer
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.QueueInteraction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/**
 * The person's interactions with the now-playing bar, the full player and the queue, in the app's own activity over
 * a fake core that plays the album's tracks one after the other. [PlaybackBarInteractionTest] tests the bar's pause
 * and resume.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class PlayerInteractionTest : InteractionOnFake() {
    private val first = twelveDiscTrack(1, 1)
    private val second = twelveDiscTrack(1, 2)
    private val third = twelveDiscTrack(1, 3)

    private val player get() = handle.playback as FakePlayer

    @Before
    fun playTheFirstTrack() {
        openLibrary()
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(first).performClick()
        compose.waitForIdle()
        goBack()
        showsPlaying(first)
        assertEquals(listOf(Triple(RunLibrary.RELEASE_ID, RunLibrary.trackId(1, 1), false)), player.playReleaseCalls)
    }

    /** The bar names [title] as the playing track. */
    private fun showsPlaying(title: String) {
        compose.onNode(hasContentDescription("Now playing, $title", substring = true)).assertExists()
    }

    @Test
    fun nextPlaysTheNextTrack() {
        perform(
            Interaction.NEXT_TRACK,
            action = { compose.onNodeWithContentDescription("Next").performClick() },
            shows = { showsPlaying(second) },
        )
        assertEquals(listOf("nextTrack"), player.transportCalls)
    }

    @Test
    fun previousPlaysThePreviousTrack() {
        compose.onNodeWithContentDescription("Next").performClick()
        showsPlaying(second)
        compose.onNodeWithContentDescription("Pause").performClick()
        compose.waitForIdle()
        perform(
            Interaction.PREVIOUS_TRACK,
            action = { compose.onNodeWithContentDescription("Previous").performClick() },
            shows = { showsPlaying(first) },
        )
        assertEquals(listOf("nextTrack", "previousTrack"), player.transportCalls)
    }

    @Test
    fun aTapOnTheBarOpensTheFullPlayer() =
        perform(
            Interaction.OPEN_FULL_PLAYER,
            action = { compose.onNode(hasContentDescription("Now playing, $first", substring = true)).performClick() },
            shows = { compose.onNodeWithContentDescription("Collapse").assertIsDisplayed() },
        )

    @Test
    fun collapseClosesTheFullPlayer() {
        openTheFullPlayer()
        perform(
            Interaction.COLLAPSE_FULL_PLAYER,
            action = { compose.onNodeWithContentDescription("Collapse").performClick() },
            shows = { compose.onNodeWithContentDescription("Collapse").assertDoesNotExist() },
        )
    }

    @Test
    fun muteMutesThePlayer() {
        openTheFullPlayer()

        compose.onNodeWithContentDescription("Mute").performClick()
        compose.waitForIdle()

        compose.onNodeWithContentDescription("Unmute").assertIsDisplayed()
        assertEquals(listOf("setMuted true"), player.transportCalls)
    }

    @Test
    fun aMuteTheDatabaseCannotStoreShowsItsFailure() {
        player.muteFailure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "the disk is full")
        openTheFullPlayer()

        compose.onNodeWithContentDescription("Mute").performClick()

        compose.waitForText("Something went wrong reading your library.")
        compose.onNodeWithContentDescription("Mute").assertExists()
        assertEquals(listOf("setMuted true"), player.transportCalls)
    }

    private fun openTheFullPlayer() {
        compose.onNode(hasContentDescription("Now playing, $first", substring = true)).performClick()
        compose.waitForIdle()
    }

    @Test
    fun queueOpensThePlayingTrackAndWhatFollows() =
        perform(
            QueueInteraction.OPEN_QUEUE,
            action = { compose.onNodeWithContentDescription("Queue").performClick() },
            shows = {
                compose.onNodeWithText("Now playing").assertIsDisplayed()
                compose.onAllNodesWithText(second).onFirst().assertIsDisplayed()
            },
        )

    @Test
    fun aTapOnAQueuedTrackSkipsToIt() {
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        perform(
            QueueInteraction.SKIP_TO_QUEUE_ENTRY,
            action = { compose.onAllNodesWithText(third).onFirst().performClick() },
            shows = { showsPlaying(third) },
        )
        assertEquals(listOf("skipToEntry entry-3"), player.transportCalls)
    }

    @Test
    fun removeFromQueueTakesTheTrackOut() {
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        perform(
            QueueInteraction.REMOVE_FROM_QUEUE,
            action = {
                compose.onAllNodesWithText(second).onFirst().performTouchInput { longClick() }
                compose.onNodeWithText("Remove from queue").performClick()
            },
            shows = { compose.onAllNodesWithText(second).assertCountEquals(0) },
        )
        assertEquals(listOf("removeEntry entry-2"), player.transportCalls)
    }

    @Test
    fun aDragMovesTheQueueTrack() {
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        val row = compose.onAllNodesWithText(second).onFirst()

        fun top(title: String) =
            compose
                .onAllNodesWithText(title)
                .onFirst()
                .fetchSemanticsNode()
                .positionInRoot.y
        val oneRow = top(third) - top(second)

        perform(
            QueueInteraction.DRAG_QUEUE_ENTRY,
            action = {
                compose.lift(row)
                compose.onNodeWithText("Remove from queue").assertIsDisplayed()
                compose.drag(row, oneRow)
                compose.onNodeWithText("Remove from queue").assertDoesNotExist()
                compose.release(row)
            },
            shows = { assertTrue(top(third) < top(second)) },
        )
        assertEquals(listOf("reorderEntry entry-2"), player.transportCalls)
    }
}
