package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.CoreAnswered
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.StartingLibraries
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.createLibraryOnMemoryStorage
import fm.bae.app.createRunLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeHost
import java.io.File

/**
 * [BaeTestApp] launched with the deletion of a second library cut off partway, which the first listing finishes while
 * the keychain refuses it, as a locked one does.
 */
class LockedKeychainListingTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() =
            StartingLibraries.BuiltAtLaunch(createLibraries = { host ->
                val second =
                    createLibraryOnMemoryStorage(host, "UI Test", "UI Test Phone", "bae-second-library", SECOND_LIBRARY)
                createRunLibrary(host)
                // A cut deletion leaves the library's folder under this name (coven E1).
                val store = File(storesDirectory, second)
                check(store.renameTo(File(storesDirectory, ".coven-delete-$second"))) {
                    "could not cut off deleting $store"
                }
                // The phones' build on this machine refuses the next listing's first keychain call for this file.
                check(File(filesDir, ".bae/host-test-keychain-refusal").createNewFile()) {
                    "could not lock the keychain"
                }
            })
}

/** Retry on the screen of a failed library listing, which lists again once the keychain answers. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LockedKeychainListingTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryListingRetryInteractionTest : InteractionOnCore() {
    @Test
    fun retryListsAgainAndOpensTheLibrary() {
        val app = compose.activity.application as BaeTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        compose.waitThrough("Could not list the libraries on this device")
        compose.waitForIdle()

        perform(
            Interaction.RETRY_LIBRARY_LISTING,
            {
                compose.onNodeWithText("Retry").performClick()
                compose.waitThrough(TWELVE_DISC_ALBUM)
                compose.awaitSync()
            },
        ) {
            compose.requireShown(TWELVE_DISC_ALBUM)
        }
    }
}
