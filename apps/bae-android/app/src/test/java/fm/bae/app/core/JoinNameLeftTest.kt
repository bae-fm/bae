package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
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

/** The person of a new phone taps Back on the step that asks their name for a join, and the welcome shows its code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class JoinNameLeftTest {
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

            val counter = compose.counting { compose.onNodeWithContentDescription("Back").performClick() }

            compose.requireShown("Scan code")
            compose.requireShown("Enter code")
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.LEAVE_JOIN_NAME, counter))
        }
    }
}
