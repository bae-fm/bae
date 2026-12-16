package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException

/** The person retries a busy library from the failed open screen. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class BusyOpenInteractionTest : LifecycleInteraction() {
    @Test
    fun retryOpensTheLibraryOnceNothingHoldsIt() {
        openLibrary()
        compose.reachWelcome()
        val busy = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "database is busy")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.Failed(busy))
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown("The library did not open")
        compose.onAllNodesWithText("Reset from cloud…").assertCountEquals(0)

        device.openFailures = emptyMap()
        perform(Interaction.RETRY_OPEN, { compose.clickText("Retry") }) {
            compose.requireShown("No albums yet")
            assertEquals(
                List(2) { LifecycleCall.Open(SECOND_LIBRARY_ID, true) },
                device.calls.filterIsInstance<LifecycleCall.Open>().drop(1),
            )
        }
    }
}
