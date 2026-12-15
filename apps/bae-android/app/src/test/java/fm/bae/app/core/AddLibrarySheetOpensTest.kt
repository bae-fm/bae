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

/** The person taps Add library on the welcome that lists a library, and a sheet offers Scan code and Enter code. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class AddLibrarySheetOpensTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theSheetOffersScanAndEnterCode() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.reachWelcome()

        val counter = compose.counting { compose.onNodeWithText("Add library").performClick() }

        compose.requireShown("Scan code")
        compose.requireShown("Enter code")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.OPEN_ADD_LIBRARY, counter))
    }
}
