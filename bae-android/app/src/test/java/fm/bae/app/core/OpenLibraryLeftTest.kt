package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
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

/**
 * The person chooses Remove… on the open library's row of the Libraries screen: the library closes, and the welcome
 * asks whether to remove it.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class OpenLibraryLeftTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeAsksToRemoveTheLibrary() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()

        val counter = compose.counting { compose.chooseRemoveOnOpenLibrary() }

        compose.onNode(hasText(REMOVE_ASK, substring = true)).assertIsDisplayed()
        compose.requireShown("Cancel")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.LEAVE_OPEN_LIBRARY, counter))
    }
}
