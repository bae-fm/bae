package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the screens of a removal that stopped partway. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedRemovalInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    /**
     * Removes the second library while core can't delete its folder, after the device left it, then opens it, which
     * shows the screen that finishes the removal.
     */
    private fun reachDeletionUnfinished() {
        openLibrary()
        compose.openLibraries()
        whileReadOnly(app.storesDirectory) {
            compose.chooseOnOtherLibrary("Remove…")
            compose.waitForIdle()
            compose.clickText("Remove")
            compose.waitThrough("Could not remove $SECOND_LIBRARY")
        }
        compose.clickText("OK")
        compose.tapLibrary()
        compose.waitThrough("Finish removing this library")
        compose.waitForIdle()
    }

    @Test
    fun finishRemovalOpensTheOtherLibrary() {
        reachDeletionUnfinished()

        perform(
            Interaction.FINISH_REMOVAL,
            {
                compose.onNodeWithText("Finish removing this library").performClick()
                compose.waitUntilShown(TWELVE_DISC_ALBUM)
                compose.awaitSync()
            },
        ) {
            compose.openLibraries()
            compose.onAllNodesWithText(SECOND_LIBRARY).assertCountEquals(0)
        }
    }

    @Test
    fun cancelReturnsToTheOpenLibrary() {
        reachDeletionUnfinished()

        perform(Interaction.CANCEL_FINISH_REMOVAL, { compose.clickText("Cancel") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachDeletionUnfinished()

        perform(Interaction.LEAVE_DELETION_UNFINISHED, ::goBack) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
