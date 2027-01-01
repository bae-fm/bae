package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextReplacement
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.deviceName
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

private const val NO_ANSWER = "The computer that keeps this library does not answer"

/** The computer that keeps a code's library does not answer: the code stays as the person gave it, with Try again. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class CodeTriedAgainTest : WelcomeInteraction() {
    private val join get() = WelcomeCall.Join(INVITE_CODE, JOINER, deviceName(compose.activity))

    /** Joins with the invite while the computer does not answer, which brings the code back. */
    private fun joinUnanswered() {
        settleLaunch()
        device.computerAway = true
        compose.reachJoinName()
        compose.typeJoinName()
        compose.clickText("Join")
        compose.onNodeWithText(NO_ANSWER).assertIsDisplayed()
        compose.onNodeWithText("Check that it is awake and that the library is open there in bae.").assertIsDisplayed()
    }

    @Test
    fun tryAgainRunsTheSameJoin() {
        joinUnanswered()
        device.computerAway = false
        val before = device.calls.size

        perform(Interaction.TRY_CODE_AGAIN, { compose.clickText("Try again") }) {
            compose.requireShown("Waiting for $INVITER to let you in…")
            compose.onNodeWithText(NO_ANSWER).assertDoesNotExist()
            assertEquals(listOf(join, WelcomeCall.SetJoinScreenShown(true)), device.calls.drop(before))
        }
    }

    /** Another code is another library's, so the notice leaves and the button reads the code. */
    @Test
    fun changingTheCodeOffersContinue() {
        joinUnanswered()
        val before = device.calls

        perform(Interaction.CHANGE_UNANSWERED_CODE, { compose.onNode(hasSetTextAction()).performTextReplacement(RESTORE_CODE) }) {
            compose.onNodeWithText(NO_ANSWER).assertDoesNotExist()
            compose.onNodeWithText("Try again").assertDoesNotExist()
            compose.onNodeWithText("Continue").assertIsEnabled()
            assertEquals(before, device.calls)
        }
        compose.clickText("Continue")
        compose.requireShown("Enter your credentials for your S3 storage.")
    }

    @Test
    fun cancelForgetsTheCode() {
        joinUnanswered()
        val before = device.calls

        perform(Interaction.CANCEL_UNANSWERED_CODE, { compose.clickText("Cancel") }) {
            compose.onNodeWithText(NO_ANSWER).assertDoesNotExist()
            assertEquals(before, device.calls)
        }
        compose.clickText("Enter code")
        compose.onNodeWithText("Try again").assertDoesNotExist()
        compose.onNodeWithText("Continue").assertIsDisplayed()
    }
}
