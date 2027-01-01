package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.deviceName
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_sync.BridgeCopyReset
import uniffi.bae_bridge_sync.BridgeCopyResetNotice

/** A switch to a damaged cloud library offers to reset it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class ResetFromCloudInteractionTest : LifecycleInteraction() {
    private fun reachResetOffered() {
        openLibrary()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseDamaged, "library database is damaged")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.ResetOffered(BridgeStoredAt.Cloud, failure))
        compose.openLibraries()
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown("The library did not open")
        assertEquals(LifecycleCall.Open(SECOND_LIBRARY_ID, true), device.calls.last())
    }

    private fun prepareCall() = LifecycleCall.PrepareReset(SECOND_LIBRARY_ID, deviceName(compose.activity))

    private val behind =
        BridgeCopyReset(
            BridgeStoredAt.Cloud,
            BridgeCopyResetNotice(BridgeMessage("core.sync.copy_reset.notice", emptyList()), emptyList()),
        )

    /** Core decides the open copy is behind, and the reset did not keep what the notice says. */
    private fun decideCopyIsBehind() {
        handle.sync().copyBehind.complete(behind)
        compose.waitForIdle()
    }

    private val fileRefused =
        BridgeException.Diagnostic(BridgeErrorCategory.Storage(BridgeStorageFailure.File), "could not replace library files")

    private val signedOutOfDropbox =
        BridgeException.Diagnostic(BridgeErrorCategory.SignedOut(BridgeCloudProvider.DROPBOX), "Dropbox refused the saved sign-in")

    /** The calls that confirmed a reset, with or without a new sign-in. */
    private fun confirmations() = device.calls.filter { it is LifecycleCall.ConfirmReset || it is LifecycleCall.ConfirmResetSignedIn }

    /** The open library's copy is behind, and the provider refuses the sign-in of its reset. */
    private fun reachRefusedReset() {
        openLibrary()
        device.confirmResetFailure = signedOutOfDropbox
        decideCopyIsBehind()
        compose.requireShown("Sign in again…")
    }

    private val copyResetNotice =
        "Another installation of this device had newer changes, so bae reset this device’s copy from the cloud."

    @Test
    fun retryAfterACopysFailedResetShowsItsNoticeOverTheLibrary() {
        openLibrary()
        device.confirmResetFailure = fileRefused
        decideCopyIsBehind()
        compose.requireShown("Could not reset from cloud")

        device.confirmResetFailure = null
        perform(Interaction.RETRY_RESET, { compose.clickText("Retry") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            compose.requireShown(copyResetNotice)
        }
    }

    /** Core decides that the library is behind as the person leaves it for another: the other opens, and nothing resets. */
    @Test
    fun aDecisionAboutALibraryThatIsClosingResetsNothing() {
        openLibrary()
        val left = handle.sync().copyBehind
        device.onClose = { left.complete(behind) }

        compose.openLibraries()
        compose.clickText(SECOND_LIBRARY)

        compose.requireShown("No albums yet")
        assertEquals(emptyList<LifecycleCall>(), device.calls.filterIsInstance<LifecycleCall.PrepareReset>())
        assertEquals(emptyList<LifecycleCall>(), confirmations())
    }

    @Test
    fun aCopysResetThatCannotBePreparedOffersRetryAndKeepsItsNotice() {
        openLibrary()
        device.prepareResetFailure = fileRefused
        decideCopyIsBehind()
        compose.requireShown("Could not reset from cloud")

        device.prepareResetFailure = null
        compose.clickText("Retry")
        compose.requireShown(copyResetNotice)
    }

    @Test
    fun resetFromCloudShowsItsWarning() {
        reachResetOffered()
        compose.requireShown("Something is wrong with this library’s data.")
        compose.onAllNodesWithText("Retry").assertCountEquals(0)

        perform(Interaction.OPEN_RESET_WARNING, { compose.clickText("Reset from cloud…") }) {
            compose.requireShown("Reset from cloud?")
            assertEquals(listOf(prepareCall()), device.calls.filterIsInstance<LifecycleCall.PrepareReset>())
            assertEquals(emptyList<LifecycleCall.ConfirmReset>(), device.calls.filterIsInstance<LifecycleCall.ConfirmReset>())
        }
    }

    @Test
    fun cancelLeavesTheResetOffered() {
        reachResetOffered()
        compose.clickText("Reset from cloud…")
        val before = device.calls

        perform(Interaction.CANCEL_RESET, { compose.clickText("Cancel") }) {
            compose.onAllNodesWithText("Reset from cloud?").assertCountEquals(0)
            compose.requireShown("Reset from cloud…")
            assertEquals(before, device.calls)
        }
    }

    @Test
    fun resetLoadsTheLibraryAgainAndOpensIt() {
        reachResetOffered()
        compose.clickText("Reset from cloud…")

        perform(Interaction.CONFIRM_RESET, { compose.clickText("Reset") }) {
            compose.requireShown("No albums yet")
            val calls = device.calls
            assertEquals(listOf(LifecycleCall.ConfirmReset(SECOND_LIBRARY_ID)), calls.filterIsInstance<LifecycleCall.ConfirmReset>())
            assertEquals(listOf(OpenPrepared(SECOND_LIBRARY_ID, true)), calls.filterIsInstance<OpenPrepared>())
        }
    }

    @Test
    fun retryResetsAgainAndOpensTheLibrary() {
        reachResetOffered()
        device.confirmResetFailure = fileRefused
        compose.clickText("Reset from cloud…")
        compose.clickText("Reset")
        compose.requireShown("Could not reset from cloud")

        device.confirmResetFailure = null
        perform(Interaction.RETRY_RESET, { compose.clickText("Retry") }) {
            compose.requireShown("No albums yet")
            assertEquals(List(2) { prepareCall() }, device.calls.filterIsInstance<LifecycleCall.PrepareReset>())
            assertEquals(
                List(2) { LifecycleCall.ConfirmReset(SECOND_LIBRARY_ID) },
                device.calls.filterIsInstance<LifecycleCall.ConfirmReset>(),
            )
        }
    }

    @Test
    fun detailsShowsWhyTheLibraryDidNotOpen() {
        reachResetOffered()
        val before = device.calls

        perform(Interaction.SHOW_OPEN_FAILURE_DETAILS, { compose.clickText("Details") }) {
            compose.onNodeWithText("library database is damaged", substring = true).assertExists()
            compose.requireShown("OK")
            assertEquals(before, device.calls)
        }
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachResetOffered()
        val before = device.calls

        perform(Interaction.LEAVE_RESET_OFFERED, ::goBack) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(before, device.calls)
        }
    }

    @Test
    fun aRefusedResetNamesTheProviderAndOffersSignInAgain() {
        reachRefusedReset()

        compose.requireShown("Could not reset from cloud")
        compose.requireShown("Signed out of Dropbox")
        compose.onAllNodesWithText("Retry").assertCountEquals(0)
    }

    @Test
    fun signInAgainResetsWithoutAskingAndShowsTheNoticeOverTheLibrary() {
        reachRefusedReset()

        perform(Interaction.SIGN_IN_AGAIN_RESET, { compose.clickText("Sign in again…") }) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            compose.requireShown(copyResetNotice)
            compose.onAllNodesWithText("Reset from cloud?").assertCountEquals(0)
            assertEquals(
                listOf(LifecycleCall.ConfirmReset(RUN_LIBRARY_ID), LifecycleCall.ConfirmResetSignedIn(RUN_LIBRARY_ID)),
                confirmations(),
            )
        }
    }

    @Test
    fun aClosedSignInPageShowsTheRefusalAgain() {
        reachRefusedReset()
        device.confirmResetSignedInFailure = BridgeException.Cancelled()

        compose.clickText("Sign in again…")
        compose.waitForIdle()

        assertEquals(
            listOf(LifecycleCall.ConfirmReset(RUN_LIBRARY_ID), LifecycleCall.ConfirmResetSignedIn(RUN_LIBRARY_ID)),
            confirmations(),
        )
        compose.requireShown("Could not reset from cloud")
        compose.requireShown("Signed out of Dropbox")
        compose.requireShown("Sign in again…")
    }
}
