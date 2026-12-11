package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person confirms deleting a saved restore code, and the welcome lists it no more. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeletedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theCodeLeavesTheList() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachSavedCode()
        compose.chooseDeleteSavedCode()

        val counter = compose.counting { compose.onNodeWithText("Delete").performClick() }

        assertTrue(compose.onAllNodesWithText(SAVED_CODES_LISTED).fetchSemanticsNodes().isEmpty())
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.DELETE_SAVED_CODE, counter))
    }
}
