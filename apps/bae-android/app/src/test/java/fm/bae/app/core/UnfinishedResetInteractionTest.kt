package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.fakecore.OpenPrepared
import fm.bae.app.fakecore.ResumeReplacement
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOpenException
import uniffi.bae_bridge_shared.BridgeReplacedBy
import uniffi.bae_bridge_shared.BridgeStorageFailure
import uniffi.bae_bridge_shared.BridgeStoredAt

/** The person can finish a reset that stopped or go back to the open library. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class UnfinishedResetInteractionTest : LifecycleInteraction() {
    private val resume = ResumeReplacement(SECOND_LIBRARY_ID, BridgeReplacedBy.RESET)

    /** A switch to a library whose reset [from] where it is stored stopped, whose [finish] then fails. */
    private fun reachResetUnfinished(
        from: BridgeStoredAt = BridgeStoredAt.Cloud,
        finish: String = "Finish reset from cloud",
    ) {
        openLibrary()
        val failure = BridgeException.Diagnostic(BridgeErrorCategory.Storage(BridgeStorageFailure.File), "could not replace library files")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.ResetUnfinished(from, failure))
        device.resumeReplacementFailure = failure
        compose.openLibraries()
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown(finish)
        assertEquals(listOf(resume), device.calls.filterIsInstance<ResumeReplacement>())
    }

    @Test
    fun finishResetOpensTheLibrary() {
        reachResetUnfinished()
        device.resumeReplacementFailure = null

        perform(Interaction.FINISH_RESET, { compose.clickText("Finish reset from cloud") }) {
            compose.requireShown("No albums yet")
            val calls = device.calls
            assertEquals(listOf(resume, resume), calls.filterIsInstance<ResumeReplacement>())
            assertEquals(listOf(OpenPrepared(SECOND_LIBRARY_ID, true)), calls.filterIsInstance<OpenPrepared>())
        }
    }

    /** The finish of a library that a computer keeps names the computer, and so does the title of its failure. */
    @Test
    fun finishingNamesTheComputerThatKeepsTheLibrary() {
        reachResetUnfinished(BridgeStoredAt.Computer("Ana’s Mac"), finish = "Finish reset from Ana’s Mac")

        compose.requireShown("Could not reset from Ana’s Mac")
    }

    @Test
    fun backReturnsToTheOpenLibrary() {
        reachResetUnfinished()
        val before = device.calls

        perform(Interaction.LEAVE_RESET_UNFINISHED, ::goBack) {
            compose.requireShown(TWELVE_DISC_ALBUM)
            assertEquals(before, device.calls)
        }
    }

    @Test
    fun signInAgainFinishesTheResetAndOpensTheLibrary() {
        openLibrary()
        val refused =
            BridgeException.Diagnostic(BridgeErrorCategory.SignedOut(BridgeCloudProvider.DROPBOX), "Dropbox refused the saved sign-in")
        device.openFailures = mapOf(SECOND_LIBRARY_ID to BridgeOpenException.ResetUnfinished(BridgeStoredAt.Cloud, refused))
        device.resumeReplacementFailure = refused
        compose.openLibraries()
        compose.clickText(SECOND_LIBRARY)
        compose.requireShown("Signed out of Dropbox")
        compose.onAllNodesWithText("Finish reset from cloud").assertCountEquals(0)

        perform(Interaction.SIGN_IN_AGAIN_UNFINISHED_RESET, { compose.clickText("Sign in again…") }) {
            compose.requireShown("No albums yet")
            val calls = device.calls
            assertEquals(listOf(resume), calls.filterIsInstance<ResumeReplacement>())
            assertEquals(
                listOf(LifecycleCall.FinishResetSignedIn(SECOND_LIBRARY_ID)),
                calls.filterIsInstance<LifecycleCall.FinishResetSignedIn>(),
            )
            assertEquals(listOf(OpenPrepared(SECOND_LIBRARY_ID, true)), calls.filterIsInstance<OpenPrepared>())
        }
    }
}
