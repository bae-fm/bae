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
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the now-playing bar, the full player and the queue, in the app's own activity over
 * the real core, which plays the album's silent tracks. [PlaybackSettlesOnCoreTest] tests the bar's pause and resume.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class PlayerInteractionTest : InteractionOnCore() {
    private val first = twelveDiscTrack(1, 1)
    private val second = twelveDiscTrack(1, 2)
    private val third = twelveDiscTrack(1, 3)

    @Before
    fun playTheFirstTrack() {
        openLibrary()
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(first).performClick()
        compose.waitForIdle()
        goBack()
        showsPlaying(first)
    }

    /** The bar names [title] as the playing track. */
    private fun showsPlaying(title: String) {
        compose.waitUntil(HANG_GUARD_MS) {
            compose
                .onAllNodes(hasContentDescription("Now playing, $title", substring = true))
                .fetchSemanticsNodes()
                .isNotEmpty()
        }
    }

    @Test
    fun nextPlaysTheNextTrack() =
        perform(
            Interaction.NEXT_TRACK,
            action = { compose.onNodeWithContentDescription("Next").performClick() },
            shows = { showsPlaying(second) },
        )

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
        compose.onNode(hasContentDescription("Now playing, $first", substring = true)).performClick()
        compose.waitForIdle()
        perform(
            Interaction.COLLAPSE_FULL_PLAYER,
            action = { compose.onNodeWithContentDescription("Collapse").performClick() },
            shows = { compose.onNodeWithContentDescription("Collapse").assertDoesNotExist() },
        )
    }

    @Test
    fun queueOpensThePlayingTrackAndWhatFollows() =
        perform(
            Interaction.OPEN_QUEUE,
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
            Interaction.SKIP_TO_QUEUE_ENTRY,
            action = { compose.onAllNodesWithText(third).onFirst().performClick() },
            shows = { showsPlaying(third) },
        )
    }

    @Test
    fun removeFromQueueTakesTheTrackOut() {
        compose.onNodeWithContentDescription("Queue").performClick()
        compose.waitForIdle()
        perform(
            Interaction.REMOVE_FROM_QUEUE,
            action = {
                compose.onAllNodesWithText(second).onFirst().performTouchInput { longClick() }
                compose.onNodeWithText("Remove from queue").performClick()
            },
            shows = { compose.onAllNodesWithText(second).assertCountEquals(0) },
        )
    }
}
