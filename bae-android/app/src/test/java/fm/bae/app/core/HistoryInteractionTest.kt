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
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the History screen, in the app's own activity over the real core. The run's library
 * starts with no plays, so a test that needs one plays a track of the album until core records the play.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class HistoryInteractionTest : InteractionOnCore() {
    private val played = twelveDiscTrack(1, 1)

    @Before
    fun openTheLibrary() = openLibrary()

    /** Plays [played] from the album's page, and returns to the library. */
    private fun playATrack() {
        compose.onNodeWithText(TWELVE_DISC_ALBUM).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(played).performClick()
        compose.waitForIdle()
        goBack()
    }

    /** Opens History once core has recorded the play of [played], which the screen shows as its row. */
    private fun openHistoryWithAPlay() {
        playATrack()
        chooseFromPersonMenu("History")
        // The play counts once half of its second has played, which no signal of the app tells.
        compose.waitUntil(HANG_GUARD_MS) { compose.onAllNodesWithText(played).fetchSemanticsNodes().isNotEmpty() }
        compose.waitForIdle()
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
            action = {
                compose.onNodeWithText("History").performClick()
                compose.waitUntil(HANG_GUARD_MS) { compose.onAllNodesWithText(played).fetchSemanticsNodes().isNotEmpty() }
            },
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
