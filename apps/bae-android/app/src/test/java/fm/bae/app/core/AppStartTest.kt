package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.ListLibraries
import fm.bae.app.fakecore.StartApp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeLibraryState
import uniffi.bae_bridge.BridgeUnfinishedRemoval
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.bridgeResetWords

/**
 * What the phone shows for each thing core finds as the app starts (spec §9.1). No test here has a work budget: the app
 * starts with no input.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class AppStartTest : LifecycleInteraction() {
    private val failure = BridgeException.Diagnostic(BridgeErrorCategory.Network, "the storage did not answer")
    private val open = LifecycleCall.Open(RUN_LIBRARY_ID, restorePlayback = true)

    /** What the app drew on its way to the screen it settled on. */
    private val drawn = mutableSetOf<String>()

    override fun beforeAnswer() {
        drawn += shownContent(compose.activity)
    }

    /** Starts the app on a first library that [failure] keeps from opening. */
    private fun startOn(failure: BridgeOpenException) {
        device.openFailures = mapOf(RUN_LIBRARY_ID to failure)
        settleLaunch()
        assertEquals(listOf(StartApp, open), device.calls)
    }

    private fun requireDrawn(text: String) = assertTrue("\"$text\" is not in $drawn", text in drawn)

    /** The screen's Details show [detail], what the error behind the screen says. */
    private fun requireDetail(detail: String) {
        compose.clickText("Details")
        compose.onNodeWithText(detail, substring = true).assertExists()
    }

    @Test
    fun theFirstLibraryOpens() {
        openLibrary()

        requireDrawn("Finding your libraries…")
        requireDrawn("Opening the library…")
        assertEquals(listOf(StartApp, open, ListLibraries), device.calls)
    }

    @Test
    fun aStoppedResetFinishesAndTheLibraryOpens() {
        val cloud = BridgeStoredAt.Cloud
        device.list(RUN_LIBRARY_ID, BridgeLibraryState.ResetUnfinished(cloud, bridgeResetWords(cloud).unfinished))

        openLibrary()

        requireDrawn("Resetting from cloud…")
    }

    @Test
    fun aStoppedRestoreFinishesAndTheLibraryOpens() {
        device.list(RUN_LIBRARY_ID, BridgeLibraryState.RestoreUnfinished("core.error.replacement_unfinished.restore"))

        openLibrary()

        requireDrawn("Restoring your library")
    }

    @Test
    fun aRemovalThatDeletedNothingIsToldOverTheLibrary() {
        device.removalUnfinished = BridgeUnfinishedRemoval(failure, filesRemain = false, canRetry = false)

        openLibrary()

        compose.requireShown("Could not connect. Check your network connection.")
    }

    @Test
    fun aRemovalWithFilesLeftOpensNoLibrary() {
        device.removalUnfinished = BridgeUnfinishedRemoval(failure, filesRemain = true, canRetry = true)

        settleLaunch()

        compose.requireShown("Could not remove the library")
        compose.requireShown("Retry")
        assertEquals(listOf(StartApp), device.calls)
    }

    @Test
    fun aFailedListingShowsWhy() {
        device.listingFailure = failure

        settleLaunch()

        compose.requireShown("Could not list the libraries on this device")
        compose.requireShown("Retry")
        requireDetail("the storage did not answer")
    }

    @Test
    fun aDeviceWithNoLibraryShowsTheWelcome() {
        device.removeAll()

        settleLaunch()

        compose.requireShown("Enter code")
    }

    @Test
    fun anUnreadableLibraryShowsWhy() {
        val unreadable = BridgeException.Diagnostic(BridgeErrorCategory.Database, "the settings are no text")
        device.list(RUN_LIBRARY_ID, BridgeLibraryState.Unreadable(unreadable))

        settleLaunch()

        compose.requireShown("The library did not open")
        assertEquals(listOf(StartApp), device.calls)
        requireDetail("the settings are no text")
    }

    @Test
    fun aRefusedSignInOffersToSignInAgain() {
        val refused = BridgeException.Diagnostic(BridgeErrorCategory.SignedOut(BridgeCloudProvider.DROPBOX), "refused")

        startOn(BridgeOpenException.ResetUnfinished(BridgeStoredAt.Cloud, refused))

        compose.requireShown("Signed out of Dropbox")
        compose.requireShown("Sign in again…")
        compose.onAllNodesWithText("Finish reset from cloud").assertCountEquals(0)
    }

    @Test
    fun aFailedFinishOfAResetOffersToFinishIt() {
        startOn(BridgeOpenException.ResetUnfinished(BridgeStoredAt.Computer("Ana’s Mac"), failure))

        requireDrawn("Resetting from Ana’s Mac…")
        compose.requireShown("Could not reset from Ana’s Mac")
        compose.requireShown("Finish reset from Ana’s Mac")
    }

    @Test
    fun aFailedFinishOfARestoreAsksForTheCode() {
        startOn(BridgeOpenException.RestoreUnfinished(failure))

        requireDrawn("Restoring your library")
        compose.requireShown("Finish restoring this library")
        compose.requireShown("Enter code")
        compose.requireShown("Details")
    }

    @Test
    fun aCancelledRestoreAsksForTheCodeAndShowsNoFailure() {
        startOn(BridgeOpenException.RestoreUnfinished(BridgeException.Cancelled()))

        compose.requireShown("Finish restoring this library")
        compose.requireShown("Enter code")
        compose.onAllNodesWithText("Details").assertCountEquals(0)
    }

    @Test
    fun aDamagedCopyOffersItsReset() {
        startOn(BridgeOpenException.ResetOffered(BridgeStoredAt.Cloud, failure))

        compose.requireShown("Something is wrong with this library’s data.")
        compose.requireShown("Reset from cloud…")
    }

    @Test
    fun aLibraryStillBeingRemovedOffersToFinishTheRemoval() {
        startOn(BridgeOpenException.DeletionUnfinished(failure))

        compose.requireShown("Removing this library from this device did not finish.")
        compose.requireShown("Finish removing this library")
    }

    @Test
    fun aLockedKeychainShowsWhyTheLibraryDidNotOpen() {
        val locked = BridgeException.Diagnostic(BridgeErrorCategory.KeyringLocked, "the keychain refused the read")

        startOn(BridgeOpenException.KeychainLocked(locked))

        compose.requireShown("The library did not open")
        compose.requireShown("Retry")
        requireDetail("the keychain refused the read")
    }

    @Test
    fun aFailedOpenShowsWhy() {
        startOn(BridgeOpenException.Failed(failure))

        compose.requireShown("The library did not open")
        compose.requireShown("Retry")
        requireDetail("the storage did not answer")
    }
}
