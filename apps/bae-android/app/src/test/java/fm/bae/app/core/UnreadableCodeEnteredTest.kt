package fm.bae.app.core

import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person enters text that is no restore code or invite, and the welcome says so. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class UnreadableCodeEnteredTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeSaysTheCodeIsUnreadable() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachEmptyWelcome()
        compose.onNodeWithText("Enter code").performClick()
        compose.onNode(hasSetTextAction()).performTextInput("not a code")
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText("Continue").performClick() }

        compose.requireShown("This is not a restore code or an invite.")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ENTER_UNREADABLE_CODE, counter))
    }
}
