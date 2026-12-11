package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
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

/** The person chooses Delete… in a saved restore code's menu, and the welcome asks before it deletes the code. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeleteAskedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeAsksBeforeDeleting() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachSavedCode()

        val counter =
            compose.counting {
                compose.onNodeWithContentDescription("More").performClick()
                compose.onNodeWithText("Delete…").performClick()
            }

        compose.requireShown("Delete this restore code?")
        compose
            .onNode(
                hasText("from this device only. It does not delete the library, or anything in the cloud.", substring = true),
            ).assertIsDisplayed()
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.DELETE_SAVED_CODE_ASKED, counter))
    }
}
