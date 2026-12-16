package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.RemovalFailure
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** The person opens the recovery screen for a removal that stopped partway. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedRemovalInteractionTest : LifecycleInteraction() {
    private fun reachDeletionUnfinished() {
        openLibrary()
        compose.openLibraries()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "could not delete the library")
        device.removalFailure = RemovalFailure.DeletionStopped(failure)
        compose.chooseOnOtherLibrary("Remove…")
        compose.clickText("Remove")
        compose.requireShown("Could not remove $SECOND_LIBRARY")
        assertEquals(listOf(LifecycleCall.Remove(SECOND_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Remove>())

        compose.clickText("OK")
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown("Finish removing this library")
        assertEquals(LifecycleCall.Open(SECOND_LIBRARY_ID, true), device.calls.last())
    }

    @Test
    fun finishRemovalOpensTheOtherLibrary() {
        reachDeletionUnfinished()

        perform(Interaction.FINISH_REMOVAL, { compose.clickText("Finish removing this library") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(
                listOf(LifecycleCall.FinishDeletion(SECOND_LIBRARY_ID)),
                device.calls.filterIsInstance<LifecycleCall.FinishDeletion>(),
            )
            compose.openLibraries()
            compose.onAllNodesWithText(SECOND_LIBRARY).assertCountEquals(0)
        }
    }

    @Test
    fun cancelReturnsToTheOpenLibrary() {
        reachDeletionUnfinished()
        val before = device.calls

        perform(Interaction.CANCEL_FINISH_REMOVAL, { compose.clickText("Cancel") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(before, device.calls)
        }
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachDeletionUnfinished()
        val before = device.calls

        perform(Interaction.LEAVE_DELETION_UNFINISHED, ::goBack) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(before, device.calls)
        }
    }
}
