package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * Each interaction with the screen that offers Reset from cloud, which a switch to a library whose database is damaged
 * shows while the library before it stays open.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class ResetFromCloudInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    /** Damages the second library and switches to it, which offers its reset. */
    private fun reachResetOffered() {
        openLibrary()
        val store = app.secondStoreDirectory()
        damageDatabase(store)
        compose.openLibraries()
        compose.tapLibrary()
        compose.waitUntilShown("The library did not open")
        compose.waitForIdle()
    }

    @Test
    fun resetFromCloudShowsItsWarning() {
        reachResetOffered()
        compose.onNodeWithText("Something is wrong with this library’s data.").assertIsDisplayed()
        compose.onAllNodesWithText("Retry").assertCountEquals(0)

        perform(Interaction.OPEN_RESET_WARNING, { compose.clickText("Reset from cloud…") }) {
            compose.onNodeWithText("Reset from cloud?").assertIsDisplayed()
        }
    }

    @Test
    fun cancelLeavesTheResetOffered() {
        reachResetOffered()
        compose.clickText("Reset from cloud…")

        perform(Interaction.CANCEL_RESET, { compose.clickText("Cancel") }) {
            compose.onAllNodesWithText("Reset from cloud?").assertCountEquals(0)
            compose.onNodeWithText("Reset from cloud…").assertIsDisplayed()
        }
    }

    @Test
    fun resetLoadsTheLibraryAgainAndOpensIt() {
        reachResetOffered()
        compose.clickText("Reset from cloud…")

        perform(
            Interaction.CONFIRM_RESET,
            {
                compose.onNodeWithText("Reset").performClick()
                compose.waitUntilShown("No albums yet")
                compose.awaitSync()
            },
        ) {
            compose.onNodeWithText("No albums yet").assertIsDisplayed()
        }
    }

    @Test
    fun detailsShowsWhyTheLibraryDidNotOpen() {
        reachResetOffered()

        perform(Interaction.SHOW_OPEN_FAILURE_DETAILS, { compose.clickText("Details") }) {
            compose.requireShown("OK")
        }
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachResetOffered()

        perform(Interaction.LEAVE_RESET_OFFERED, ::goBack) {
            compose.requireShown(fm.bae.app.TWELVE_DISC_ALBUM)
        }
    }

}
