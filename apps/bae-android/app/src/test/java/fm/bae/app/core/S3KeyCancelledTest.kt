package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.WelcomeCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Cancel on the S3 key dialog returns to the welcome's code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = WelcomeFakeApp::class, qualifiers = "w411dp-h914dp")
class S3KeyCancelledTest : WelcomeInteraction() {
    @Test
    fun theWelcomeGoesBackToItsCodeButtons() {
        settleLaunch()
        compose.reachS3KeyDialog()
        val before = device.calls.size

        perform(Interaction.CANCEL_S3_KEY, { compose.clickText("Cancel") }) {
            compose.requireShown("Enter code")
            compose.requireShown("Scan code")
            compose.onAllNodesWithText("Enter your credentials for your S3 storage.").assertCountEquals(0)
            assertEquals(listOf(WelcomeCall.ListSavedCodes), device.calls.drop(before))
        }
    }
}
