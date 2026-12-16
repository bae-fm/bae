package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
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

/** A damaged local library shows why it could not open. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LocalSecondLibraryFakeApp::class, qualifiers = "w411dp-h914dp")
class FailedOpenInteractionTest : LifecycleInteraction() {
    @Test
    fun detailsShowsWhy() {
        openLibrary()
        compose.reachWelcome()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseDamaged, "library database is damaged")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.Failed(failure))
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown("The library did not open")
        compose.onAllNodesWithText("Reset from cloud…").assertCountEquals(0)
        val before = device.calls
        assertEquals(LifecycleCall.Open(SECOND_LIBRARY_ID, true), before.last())

        perform(Interaction.SHOW_FAILED_SCREEN_DETAILS, { compose.clickText("Details") }) {
            compose.onNodeWithText("library database is damaged", substring = true).assertExists()
            compose.requireShown("OK")
            assertEquals(before, device.calls)
        }
    }
}
