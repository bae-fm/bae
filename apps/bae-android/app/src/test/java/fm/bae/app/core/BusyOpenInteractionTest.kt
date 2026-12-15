package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.initApp

/**
 * Each interaction with the screen of a library that did not open because its database is busy: the person opens, from
 * the welcome, a library that another handle holds open.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class BusyOpenInteractionTest : InteractionOnCore() {
    private val app: BaeTestApp get() = compose.activity.application as BaeTestApp

    @Test
    fun retryOpensTheLibraryOnceNothingHoldsIt() {
        openLibrary()
        val id = app.secondStoreDirectory().name
        compose.reachWelcome()
        compose.waitThrough(SECOND_LIBRARY)
        val holder = initApp(id, false, app.bridgeHost, BridgeLibraryOpening(app.bridgeHost))
        try {
            compose.tapLibrary()
            compose.waitThrough("The library did not open")
            // The library has storage, so a reset would be offered for a failure in its data.
            compose.onAllNodesWithText("Reset from cloud…").assertCountEquals(0)
        } finally {
            holder.closeLibrary(null)
            holder.close()
        }

        perform(
            Interaction.RETRY_OPEN,
            {
                compose.onNodeWithText("Retry").performClick()
                compose.waitThrough("No albums yet")
                compose.awaitSync()
            },
        ) {
            compose.requireShown("No albums yet")
        }
    }
}
