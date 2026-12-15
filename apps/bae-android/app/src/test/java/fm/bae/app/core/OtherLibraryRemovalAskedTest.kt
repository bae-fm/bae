package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person chooses Remove… on a library of the Libraries screen that is not open, and the screen asks before it removes it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class OtherLibraryRemovalAskedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theConfirmationNamesTheLibrary() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()

        val counter = compose.counting { compose.chooseOnOtherLibrary("Remove…") }

        compose.onNode(hasText(REMOVE_ASK, substring = true) and hasText(SECOND_LIBRARY, substring = true)).assertIsDisplayed()
        compose.requireShown("Cancel")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, counter))
    }
}
