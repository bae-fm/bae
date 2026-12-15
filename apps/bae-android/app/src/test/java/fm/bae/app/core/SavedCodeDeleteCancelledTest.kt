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

/** The person cancels deleting a saved restore code, and the welcome still lists it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SavedCodeDeleteCancelledTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theCodeStaysListed() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachSavedCode()
        compose.chooseDeleteSavedCode()

        val counter = compose.counting { compose.onNodeWithText("Cancel").performClick() }

        compose.requireShown(SAVED_CODES_LISTED)
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.CANCEL_SAVED_CODE_DELETE, counter))
    }
}
