package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.NewPhoneTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person of a new phone taps OK on the step that says the invite ended, and the welcome shows its code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class JoinEndedAcknowledgedTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeShowsItsCodeButtons() {
        val app = compose.activity.application as NewPhoneTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        OtherDevice(app.diagnostics, folder).use { other ->
            compose.reachJoinName(other.inviteCode(), other.libraryName())
            compose.joinAs("New Person")
            other.declineJoinRequest()
            compose.waitUntilShown("This invite has ended")

            val counter = compose.counting { compose.onNodeWithText("OK").performClick() }

            compose.requireShown("Scan code")
            compose.requireShown("Enter code")
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ACKNOWLEDGE_ENDED_JOIN, counter))
        }
    }
}
