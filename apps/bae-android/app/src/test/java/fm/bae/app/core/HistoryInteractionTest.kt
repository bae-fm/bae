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
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** A fake core whose History lists one play, of the album's first track. */
class HistoryWithAPlayApp : FakeCoreTestApp() {
    override val core get() = FakeCoreState.runLibrary(plays = listOf(FakeCoreState.play(RunLibrary.track(1, 1))))
}

/**
 * The person's interactions with the History screen, in the app's own activity over a fake core. The run's library
 * starts with no plays; a test that needs one runs over [HistoryWithAPlayApp].
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class HistoryInteractionTest : InteractionOnFake() {
    private val played = twelveDiscTrack(1, 1)

    @Before
    fun openTheLibrary() = openLibrary()

    /** Opens History, which lists the play of [played]. */
    private fun openHistoryWithAPlay() = chooseFromPersonMenu("History")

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
    @Config(application = HistoryWithAPlayApp::class)
    fun aPlayShowsUnderTodayWithItsTrack() {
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
    @Config(application = HistoryWithAPlayApp::class)
    fun aTapOnAPlayOpensItsAlbum() {
        openHistoryWithAPlay()
        perform(
            Interaction.OPEN_PLAY_ALBUM,
            action = { compose.onNodeWithText(played).performClick() },
            shows = { compose.onAllNodesWithText(twelveDiscTrack(1, 2)).onFirst().assertIsDisplayed() },
        )
    }

    @Test
    @Config(application = HistoryWithAPlayApp::class)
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
