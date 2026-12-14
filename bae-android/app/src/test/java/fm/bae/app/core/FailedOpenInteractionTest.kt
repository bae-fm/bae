package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.SharedLibraryState
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup

/** [BaeTestApp] on a device with a second library, named [SECOND_LIBRARY], which has no storage. */
class LocalSecondLibraryTestApp : BaeTestApp() {
    override val sharedState: SharedLibraryState? get() = null

    override suspend fun createLibraries(host: BridgeHost) {
        host.createLibrary(SECOND_LIBRARY, "UI Test", "UI Test Phone", BridgeLibrarySetup(host)).use { library ->
            val handle = library.open(false)
            handle.closeLibrary(null)
            handle.close()
        }
        super.createLibraries(host)
    }
}

/**
 * Each interaction with the screen of a library that did not open: the person opens, from the welcome, a library whose
 * database is damaged and which has no storage to load it from again.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LocalSecondLibraryTestApp::class, qualifiers = "w411dp-h914dp")
class FailedOpenInteractionTest : InteractionOnCore() {
    private fun reachFailedOpen() {
        openLibrary()
        val store = (compose.activity.application as BaeTestApp).secondStoreDirectory()
        compose.reachWelcome()
        // The welcome lists each library by the name in its database, so the damage comes once it has listed them.
        compose.waitThrough(SECOND_LIBRARY)
        damageDatabase(store)
        compose.tapLibrary()
        compose.waitThrough("The library did not open")
        compose.onAllNodesWithText("Reset from cloud…").assertCountEquals(0)
    }

    @Test
    fun detailsShowsWhy() {
        reachFailedOpen()

        perform(Interaction.SHOW_FAILED_SCREEN_DETAILS, { compose.clickText("Details") }) {
            compose.requireShown("OK")
        }
    }
}
