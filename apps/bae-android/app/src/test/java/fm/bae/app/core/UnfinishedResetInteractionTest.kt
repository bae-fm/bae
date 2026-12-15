package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * Each interaction with the screen of a reset that stopped partway: the person resets a damaged library, the reset
 * stops as it swaps the new copy in, and opening the library again tries to finish it, which stops the same way.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedResetInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    @After
    fun allowTheSwap() = app.allowSwaps()

    private fun reachResetUnfinished() {
        openLibrary()
        val store = app.secondStoreDirectory()
        damageDatabase(store)
        stopSwaps(store)
        compose.openLibraries()
        compose.tapLibrary()
        compose.waitUntilShown("Reset from cloud…")
        compose.clickText("Reset from cloud…")
        compose.onNodeWithText("Reset").performClick()
        compose.waitUntilShown("Could not reset from cloud")
        compose.waitForIdle()
        goBack()
        compose.openLibraries()
        compose.tapLibrary()
        compose.waitUntilShown("Finish reset from cloud")
        compose.waitForIdle()
    }

    @Test
    fun finishResetOpensTheLibrary() {
        reachResetUnfinished()
        app.allowSwaps()

        perform(
            Interaction.FINISH_RESET,
            {
                compose.onNodeWithText("Finish reset from cloud").performClick()
                compose.waitUntilShown("No albums yet")
                compose.awaitSync()
            },
        ) {
            compose.onNodeWithText("No albums yet").assertIsDisplayed()
        }
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachResetUnfinished()

        perform(Interaction.LEAVE_RESET_UNFINISHED, ::goBack) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
