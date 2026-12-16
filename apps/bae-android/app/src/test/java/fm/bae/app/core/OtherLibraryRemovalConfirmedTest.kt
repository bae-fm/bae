package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException

/** Confirming removal clears the other library's row while the open library stays open. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class OtherLibraryRemovalConfirmedTest : LifecycleInteraction() {
    @Test
    fun theLibraryLeavesTheListAndTheOpenOneStays() {
        openLibrary()
        compose.openLibraries()
        compose.chooseOnOtherLibrary("Remove…")
        compose.waitForIdle()
        val before = device.calls.size

        perform(Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, { compose.clickText("Remove") }) {
            compose.onAllNodesWithText(SECOND_LIBRARY).assertCountEquals(0)
            compose.requireShown("Libraries")
            assertEquals(
                listOf(LifecycleCall.Open(SECOND_LIBRARY_ID, false), LifecycleCall.Remove(SECOND_LIBRARY_ID), ListLibraries),
                device.calls.drop(before),
            )
        }
    }

    private fun askToRemoveABusyLibrary() {
        openLibrary()
        compose.openLibraries()
        compose.chooseOnOtherLibrary("Remove…")
        val busy = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "database is busy")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.Failed(busy))
    }

    @Test
    fun removingABusyLibraryShowsTheFailure() {
        askToRemoveABusyLibrary()
        val before = device.calls.size

        perform(Interaction.FAIL_OTHER_LIBRARY_REMOVAL, { compose.clickText("Remove") }) {
            compose.requireShown("Could not remove $SECOND_LIBRARY")
            assertEquals(listOf(LifecycleCall.Open(SECOND_LIBRARY_ID, false)), device.calls.drop(before))
        }
    }

    @Test
    fun dismissingTheFailureLeavesTheLibraryListed() {
        askToRemoveABusyLibrary()
        compose.clickText("Remove")
        val before = device.calls.size

        perform(Interaction.DISMISS_OTHER_LIBRARY_REMOVAL_FAILURE, { compose.clickText("Cancel") }) {
            compose.onAllNodesWithText("Could not remove $SECOND_LIBRARY").assertCountEquals(0)
            compose.requireShown(SECOND_LIBRARY)
            assertEquals(emptyList<LifecycleCall>(), device.calls.drop(before))
        }
    }
}
