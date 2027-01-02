package fm.bae.app.core

import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** Retry lists the device's libraries again after the first listing fails. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = LifecycleFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryListingRetryInteractionTest : LifecycleInteraction() {
    @Test
    fun retryListsAgainAndOpensTheLibrary() {
        device.listingFailure = BridgeException.Diagnostic(BridgeErrorCategory.KeyringLocked, "keychain refused the read")
        settleLaunch()
        compose.requireShown("Could not list the libraries on this device")
        assertEquals(listOf(StartApp), device.calls)

        device.listingFailure = null
        perform(Interaction.RETRY_LIBRARY_LISTING, { compose.clickText("Retry") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(
                listOf(
                    StartApp,
                    StartApp,
                    LifecycleCall.Open(RUN_LIBRARY_ID, true),
                    ListLibraries,
                ),
                device.calls,
            )
        }
    }
}
