package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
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

/** The person taps Enter code on the welcome, and a dialog takes the code. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class CodeEntryOpensTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theDialogTakesTheCode() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachEmptyWelcome()

        val counter = compose.counting { compose.onNodeWithText("Enter code").performClick() }

        compose.requireShown("Restore code or invite")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.OPEN_CODE_ENTRY, counter))
    }
}
