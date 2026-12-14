package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeList

/**
 * The person's interactions with the History screen, in the app's own activity over the real core. The run's library
 * starts with no plays, so a test that needs one plays a track of the album, waits until core records the play,
 * and pauses, so no later track's play arrives.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class HistoryInteractionTest : InteractionOnCore() {
    private val played = twelveDiscTrack(1, 1)

    @Before
    fun openTheLibrary() = openLibrary()

    /**
     * Plays [played] from the album's page, waits until core has recorded the play, pauses, and returns to the
     * library.
     */
    private fun playATrack() {
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(played).performClick()
        awaitTheRecordedPlay()
        compose.onLibrary("pausing") { it.playbackArea.pause() }
        goBack()
    }

    /** Waits until core's count of History's plays, which core sends again on each change, has a play. */
    private fun awaitTheRecordedPlay() =
        compose.onLibrary("recording the play") { handle ->
            handle.subscribeListCount(BridgeList.History(null)).use { count ->
                do {
                    val plays = count.next().rows
                } while (plays == 0uL)
            }
        }

    /** Opens History, which holds the play of [played]. */
    private fun openHistoryWithAPlay() {
        playATrack()
        chooseFromPersonMenu("History")
    }

    @Test
    fun choosingHistoryInThePersonsMenuSaysThereAreNoPlays() {
        compose.onNodeWithContentDescription("Your menu").performClick()
        perform(
            Interaction.OPEN_HISTORY,
            action = { compose.onNodeWithText("History").performClick() },
            shows = {
                compose.onNodeWithText("No plays yet").assertIsDisplayed()
                compose.onNodeWithText("Everyone").assertIsDisplayed()
            },
        )
    }

    @Test
    fun theWhoseMenuListsEveryoneFirst() {
        chooseFromPersonMenu("History")
        perform(
            Interaction.OPEN_WHOSE_MENU,
            action = { compose.onNodeWithText("Everyone").performClick() },
            // The bar's choice and the menu's first item both say Everyone.
            shows = { compose.onAllNodesWithText("Everyone").assertCountEquals(2) },
        )
    }

    @Test
    fun choosingEveryoneClosesTheMenuAndKeepsEveryone() {
        chooseFromPersonMenu("History")
        compose.onNodeWithText("Everyone").performClick()
        compose.waitForIdle()
        perform(
            Interaction.CHOOSE_WHOSE_PLAYS,
            action = { compose.onAllNodesWithText("Everyone")[1].performClick() },
            shows = {
                compose.onAllNodesWithText("Everyone").assertCountEquals(1)
                compose.onNodeWithText("No plays yet").assertIsDisplayed()
            },
        )
    }

    @Test
    fun aPlayShowsUnderTodayWithItsTrack() {
        playATrack()
        compose.onNodeWithContentDescription("Your menu").performClick()
        perform(
            Interaction.OPEN_HISTORY_WITH_A_PLAY,
            action = { compose.onNodeWithText("History").performClick() },
            shows = {
                compose.onNodeWithText("Today").assertIsDisplayed()
                compose.onNodeWithText(played).assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTapOnAPlayOpensItsAlbum() {
        openHistoryWithAPlay()
        perform(
            Interaction.OPEN_PLAY_ALBUM,
            action = { compose.onNodeWithText(played).performClick() },
            shows = { compose.onAllNodesWithText(twelveDiscTrack(1, 2)).onFirst().assertIsDisplayed() },
        )
    }

    @Test
    fun goToAlbumInAPlaysMenuOpensItsAlbum() {
        openHistoryWithAPlay()
        compose.onNodeWithText(played).performTouchInput { longClick() }
        perform(
            Interaction.OPEN_PLAY_ALBUM_FROM_MENU,
            action = { compose.onNodeWithText("Go to album").performClick() },
            shows = { compose.onAllNodesWithText(twelveDiscTrack(1, 2)).onFirst().assertIsDisplayed() },
        )
    }
}
